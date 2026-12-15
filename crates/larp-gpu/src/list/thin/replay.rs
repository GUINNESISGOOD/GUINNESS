//! Lowering of recorded commands to a host command list.

use super::*;

/// Walk the command table while borrowing aligned slices from the payload arena.
fn commands<'a>(
    records: &'a [CommandRecord],
    words: &'a [u64],
) -> impl Iterator<Item = (u64, &'a [u64])> {
    let mut remaining = words;
    records.iter().map(move |record| {
        let (payload, tail) = remaining.split_at_checked(record.words as usize)
            .unwrap_or_else(|| crate::host::fail(format_args!("truncated replay payload")));
        remaining = tail;
        (u64::from(record.opcode), payload)
    })
}

/// A borrowed argument array is aligned by the word arena and must fit
/// entirely inside this command. Zero-length arrays preserve the API's
/// empty-array convention at call sites that require a non-null pointer.
fn payload<T>(words: &[u64], from: usize, count: usize) -> *const T {
    debug_assert!(std::mem::align_of::<T>() <= std::mem::align_of::<u64>());
    let tail = words.get(from..).unwrap_or_else(|| {
        crate::host::fail(format_args!("replay payload offset exceeds the command"))
    });
    let count_words = count.checked_mul(size_of::<T>())
        .unwrap_or_else(|| crate::host::fail(format_args!("replay payload size overflow")))
        .div_ceil(size_of::<u64>());
    if count_words > tail.len() {
        crate::host::fail(format_args!("replay argument array exceeds its command"));
    }
    tail.as_ptr().cast()
}

fn at<T>(words: &[u64], from: usize, count: usize) -> *const T {
    if count == 0 || from == words.len() {
        std::ptr::null()
    } else {
        payload(words, from, count)
    }
}

/// Consecutive root writes only mutate this recording's draw state. Keep
/// their order and never hold the state lock across a draw or other work.
#[inline]
fn root_write(op: u64) -> bool {
    matches!(op, TABLE | ROOT_VIEW | COMPUTE_CONSTANTS | GRAPHICS_CONSTANTS)
        || op == Plain::COMPUTE_CONSTANT as u64 || op == Plain::GRAPHICS_CONSTANT as u64
}

#[inline]
fn apply_root(s: &mut crate::draw::State, op: u64, w: &[u64]) {
    match op {
        TABLE => {
            let layout = (w[0] & 2 != 0).then(|| w[2]);
            s.set_table_noted(w[0] & 1 != 0, (w[0] >> 32) as u32, w[1], layout);
        }
        ROOT_VIEW => s.set_view(w[0] & 1 != 0, (w[0] >> 32) as u32, w[1], w[2]),
        COMPUTE_CONSTANTS | GRAPHICS_CONSTANTS => {
            let n = w[1] as u32 as usize;
            let ptr = at::<u32>(w, 2, n);
            // SAFETY: at checks the entire array in the aligned chunk. The
            // state copies the values before this borrowed command expires.
            let values = if ptr.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(ptr, n) } };
            s.set_constants(op == COMPUTE_CONSTANTS, w[0] as u32, values, (w[0] >> 32) as u32);
        }
        _ => s.set_constants(op == Plain::COMPUTE_CONSTANT as u64, w[0] as u32, &[w[1] as u32], w[2] as u32),
    }
}

/// Makes the calls of a stream on `list`: how many, and whether the last
/// one closed it. A recording let go of passes its calls over (all but
/// its reset and close, and the upload blocks it took).
pub(super) fn translate(list: This, chunk: &mut ReplayChunk, abandoned: &AtomicBool) -> (u64, bool) {
    let (mut calls, mut closed) = (0, false);
    let mut skip = abandoned.load(Acquire);
    let mut stream = commands(&chunk.records, &chunk.words).peekable();
    while let Some((op, w)) = stream.next() {
        calls += 1;
        if calls % 64 == 0 {
            skip = abandoned.load(Acquire);
        }
        if op == UPLOAD {
            let upload = w.first().and_then(|&index| chunk.uploads.get_mut(index as usize))
                .and_then(Option::take)
                .unwrap_or_else(|| crate::host::fail(format_args!("invalid upload in replay chunk")));
            let Upload { block, place, size, .. } = upload;
            // SAFETY: a list of ours, which this thread translates.
            let back = unsafe { &mut *list.cast_mut().cast::<List>() };
            back.uploads.lock().unwrap_or_else(|e| e.into_inner()).push(block);
            if back.host.is_some() && !skip {
                back.state.lock().unwrap_or_else(|e| e.into_inner()).upload_block(place, size);
            }
            continue;
        }
        if skip && op != CLOSE && op != RESET {
            continue;
        }
        if root_write(op) {
            with_state(list, |_, s| {
                apply_root(s, op, w);
                // Leave each 64th command to the cancellation check above.
                while calls % 64 != 63 {
                    let Some((next, words)) = stream.next_if(|(next, _)| root_write(*next)) else { break };
                    apply_root(s, next, words);
                    calls += 1;
                }
            });
            continue;
        }
        if run_plain(op, list, w) {
            continue;
        }
        let n = w.first().map_or(0, |&n| n as usize);
        match op {
            RESET => {
                // (Only whether there is an allocator is looked at.)
                let allocator: This = std::ptr::NonNull::<u64>::dangling().as_ptr().cast_const().cast();
                super::super::reset(list, allocator, w[0] as This);
            }
            SET_PIPELINE => super::super::set_pipeline(list, w[0] as This),
            CLOSE => {
                super::super::close(list);
                closed = true;
            }
            BARRIER => {
                super::super::barrier(list, n as u32, payload(w, 1, n));
            }
            BARRIER_GROUPS => {
                let carried = w.get(1) == Some(&1);
                if !carried {
                    super::super::barrier_groups(list, n as u32, std::ptr::null());
                    continue;
                }
                let mut groups = smallvec::SmallVec::<[Group; 8]>::with_capacity(n);
                let mut from = 2 + n;
                for k in 0..n {
                    let head = w[2 + k];
                    let (kind, count) = (head as u32, (head >> 32) as u32);
                    let bytes = group_record_size(kind).unwrap_or(0) * count as usize;
                    groups.push(Group { kind, count, records: at(w, from, bytes) });
                    from += bytes.div_ceil(8);
                }
                super::super::barrier_groups(list, n as u32, groups.as_ptr().cast());
            }
            VIEWPORTS => state::viewports(list, n as u32, at(w, 1, n)),
            SCISSORS => state::scissors(list, n as u32, at(w, 1, n)),
            BLEND_FACTOR => state::blend_factor(list, at(w, 1, n)),
            HEAPS => state::heaps(list, n as u32, at(w, 1, n)),
            INDEX_BUFFER => state::index_buffer(list, at(w, 1, n)),
            VERTEX_BUFFERS => {
                let views = if w[1] != 0 { payload(w, 2, (w[0] >> 32) as usize) } else { std::ptr::null() };
                state::vertex_buffers(list, w[0] as u32, (w[0] >> 32) as u32, views);
            }
            TARGETS => {
                let mut handles = [0u64; 8];
                let place = |k: usize| w[3 + k * RECORD..].as_ptr() as u64;
                for (k, h) in handles.iter_mut().enumerate().take(n) {
                    if w[1] >> k & 1 != 0 {
                        *h = place(k);
                    }
                }
                let depth = if w[2] != 0 { place(n) } else { 0 };
                state::targets(list, n as u32, handles.as_ptr(), 0, &depth);
            }
            CLEAR_RTV => {
                super::super::clear_rtv(list, w[1..].as_ptr() as u64, payload(w, 1 + RECORD, 1), n as u32, at(w, 1 + RECORD + 2, n));
            }
            CLEAR_DSV => {
                super::super::clear_dsv(
                    list,
                    w[3..].as_ptr() as u64,
                    w[1] as u32,
                    Word::unword(w[2]),
                    (w[1] >> 32) as u8,
                    n as u32,
                    at(w, 3 + RECORD, n),
                );
            }
            COPY_TEXTURE => {
                let step = size_of::<CopyLocation>().div_ceil(8);
                let boxed = (w[1] >> 32) as usize;
                super::super::copy_texture_region(
                    list,
                    payload(w, 2, 1),
                    w[0] as u32,
                    (w[0] >> 32) as u32,
                    w[1] as u32,
                    payload(w, 2 + step, 1),
                    at(w, 2 + 2 * step, boxed),
                );
            }
            _ => {}
        }
    }
    (calls, closed)
}
