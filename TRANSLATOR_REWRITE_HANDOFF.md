# Guinness translation rewrite handoff

For the engineer or coding agent continuing this work, including Grok 4.7. Snapshot for 15 December 2026 in Europe/Amsterdam. This document distinguishes implemented code, evidence from gameplay, and work still needed before Beta 5.

## User goal and operating constraints

The user rejected incremental beta patches as a substitute for rebuilding the performance-sensitive translation layer. They asked to continue a full rewrite and to publish the result as Guinness 0.4.0 Beta 5 when ready. Work covers guest command recording, translation and replay, GPU submission and dependencies, shader translation, and the resource paths affecting frame time, visible geometry, and memory use. Preserve existing draw distance and visual quality. The user wants an actual performance and reliability improvement, with figures from comparable captures. Avoid a manual FPS, RAM or VRAM cap as the solution. Temporary bounds on queues, workers and memory retention are implementation details and should follow measured headroom.

The recurring gameplay failure is palms and other objects vanishing as the user approaches them, sometimes reappearing later. Earlier builds also had texture flicker, water or moving-reflection haze, and irregular frame delivery. Treat these as separate symptoms unless a capture correlates them. No proof yet that this rewrite fixes the disappearing trees. User prefers to play the game themselves. This session compiled code without launching the game or running a benchmark.

Use English for commit messages, code comments and release notes. Do not put personal names or personal Windows profile paths in source, artifacts or public notes. Keep the beta opt-in. The user authorized publication once the rewrite is ready. Protect the current public build while work is in flight.

## Workspace and release map

- Actual Git checkout: C:\dev\guinness\repo. Its parent C:\dev\guinness also reports Git state, so use the nested checkout explicitly.
- Local development branch: codex/translator-rewrite. Last implementation commit at this snapshot: 5302e98.
- Branch base: 61c8cf7, published 0.4.0-beta.4. The rewrite branch is local at this snapshot.
- GitHub repository: GUINNESS-IS-GOOD/GUINNESS.
- Default GitHub release for the ordinary updater: v0.4.0-beta.1. It is intentionally published as a regular latest release so older launchers discover the new opt-in UI.
- Betas 2, 3 and 4 are GitHub prereleases. The launcher opt-in enumerates numbered beta prereleases and chooses by version. Stable mode uses the latest-release endpoint.
- Keep the rewrite's eventual v0.4.0-beta.5 a prerelease with latest=false. The version is still 0.4.0-beta.4 in the rewrite branch because it is not release-ready. The current RELEASE_NOTES.md is still for Beta 4.
- Runtime log: C:\Games\Guinness\logs\launcher.log. It contains multiple sessions, so split it at the engine startup line with version and build SHA.

## Local implementation commits

### 4d3a996 — Give replay chunks ownership of deferred upload buffers

In crates/larp-gpu/src/list/thin.rs, the recorder hands off a ReplayChunk that owns its deferred uploads. A replay command stores an index into that chunk rather than a raw Box pointer. The worker takes the upload once and moves the actual backing allocation to the back list. A chunk dropped before replay frees its still-owned allocations. Preserve the underlying byte address because the guest writes into that buffer. COM object references have their original independent pinning and release lifetime.

### f4c43a8 — Separate replay command boundaries from the payload arena

ReplayChunk contains a table of CommandRecord entries and a separate aligned word arena. Each record says which opcode to replay and how many words it owns. The command reader walks that table, so pointer-shaped or opcode-shaped payload data is never parsed as a header. Commands with zero payload are still recorded and handed over. Recording and translation account for both records and payload words for scheduling. Metadata buffers are reused in bounded thread-local storage. Word buffers still use the existing bounded global and thread-local pools.

### 42abe67 — Separate pending command chunks from completed replay storage

Pending work is a FIFO and completed chunks have their own storage until the back list closes. This replaces the old indexed vector with a placeholder for an in-flight chunk. Replay lowering now lives in crates/larp-gpu/src/list/thin/replay.rs. A worker can take pending work without shifting existing payload addresses. Do not recycle completed payload memory earlier without checking how replayed descriptor and barrier operations borrow it. The existing per-list ownership, completion ordering, and COM reference transfer still matter.

### e4e8ffe — Index cross-copy hazards in GPU submission planning

In crates/larp-gpu/src/host/sendprep.rs, the submission prefix has an owner-aware index of write intervals. Intervals are sorted by start. At each boundary, the index retains the furthest endpoint and the furthest endpoint of a different owner. A read refresh can find a conflicting write from another copy by binary search while excluding its own writes. The existing checks for host reads, fills, copies, arbitrary title callbacks, and title writes remain in place. Owner zero represents an unknown owner or readback. An added regression test compares the index to a direct interval scan over overlapping and disjoint intervals. Test code was compiled. Tests were not executed here.

### 98bc1af — Rebuild shader dataflow around worklists and reuse prepared IR for wave fallback

In crates/larp-shader/src/ir.rs, instruction-to-block assignment sweeps sorted leaders instead of searching each instruction. Removed the separate next-offset vector. Scalar-save reachability, register liveness, and demanded SSA values use worklists. A local save still produces its fixed outgoing value even if the block has not received incoming data, matching the old analysis. The liveness worklist uses the linked predecessor graph and the reachable block set.

In crates/larp-shader/src/emit/mod.rs, parse the container, apply guest PostFX rules, and build guest IR once. Both host wave variants consume that prepared program. The wave32 retry still happens only for the existing unsupported-lowering case on a qualifying AMD host. Native guest semantics, input and output signatures, and existing shader replacements remain part of the compatibility path. Verify shader output equivalence and consider whether a cache-key change is needed before release if emitted semantics or the cached format change.

### 9bce6dc — Request mesh pipelines during recording and diagnose unavailable draws

The strongest new evidence is from the actual Beta 4 run. On 15 December, around 18:05:30 local time, the log recorded three skipped indirect mesh commands (kind=10, stride=12, max=1) with reason "host pipeline unavailable". This identifies one real lost draw path. It does not identify which objects those draws would have rendered or whether the underlying PSO was pending or failed.

The front-list mesh bind and initial binding now request the host PSO before replay. A dedicated anticipation flag prevents workers from treating an anticipated mesh PSO as wholly unused and throwing its compiled object away before the first draw. The request starts only on actual mesh binds and uses the existing worker queue. The regular indirect draw path now reports whether creation failed, the pipeline completed after the attempted draw, the pipeline is pending, or no pipeline was bound. Relevant code is in pipeline.rs, pipeline/make.rs, draw.rs, list/thin.rs, and list/thin/replay.rs. This path was compile-checked but not exercised in-game. Check the additional retained PSOs against system RAM.

### 5302e98 — Validate variable replay arrays against command payload bounds

Replay validates the complete byte span of variable-length argument arrays against that command's aligned payload. Fixed texture-copy structures and RTV clear color use typed counts, and vertex-buffer arrays validate the recorded count. Preserve the empty-array and null-pointer behavior of each guest entry point. The full local engine build succeeded after 3 min 02 sec. It started before this final change. The release-profile compile check of both crates and their test targets succeeded separately at implementation HEAD 5302e98. A packaged Beta 5 build is still outstanding.

## Evidence and how to measure

The nearest useful historical comparison is Beta 2 versus Beta 3. Filtered to independent log intervals with at least 4,000 draws/frame. Base FPS is total frames divided by the sum of interval durations reconstructed from each interval's rate. The low is the arithmetic mean of the per-interval reported 1% lows, not a pooled full-session percentile. Memory values are per-game private physical RAM and local DXGI usage samples, not total system RAM or all-process VRAM.

| Metric | Beta 2 | Beta 3 |
| --- | ---: | ---: |
| Gameplay intervals | 34 | 26 |
| Approximate interval duration | 172.46 sec | 131.68 sec |
| Average draw calls/frame | 9,361 | 9,345 |
| Base FPS | 36.51 | 39.10 |
| Mean interval 1% low FPS | 25.78 | 29.15 |
| Average private game RAM | 12.09 GiB | 12.14 GiB |
| Average local DXGI VRAM | 11.37 GiB | 11.85 GiB |
| Peak sampled local DXGI VRAM | 11.90 GiB | 12.83 GiB |

Different drives and scene mixes still make this observational. Beta 1 ended before the first measured gameplay interval in the available log. Beta 2 logged a 209.46 ms mip drain in a 239.6 ms frame. Beta 3 logged 257.60 ms mip drain during a transition and 456.3 ms translation wait in a loading segment. Separate loading or menus from gameplay and distinguish translation wait, preparation, GPU fence wait, and display timing. When the user supplies a new test, align the route, settings, render resolution, FG state and warm/cold cache state where practical. Find the exact time at which the palms disappear and compare it with the indirect/pipeline diagnostics, not just average FPS.

## Follow-up after cbc5718

A staged mip `Shows` is published only when its host texture was created and every upload or copy into it in that drain was recorded. Otherwise the previous shown texture stays, and the failed waiting entry is dropped so a later change is not stuck behind it. The failure is still remembered by `Hosted::texture`, so the same allocation is not retried without a new source payload. Indirect mesh skips now log the pipeline key, mesh shader hash, frame, and whether creation failed, is still pending, or was never bound. This does not prove the palm-tree path is fixed. `cargo check --release -p larp-shader --tests --locked --target x86_64-pc-windows-msvc` succeeded. The same check for `larp-gpu` did not run to completion on this machine: the Windows SDK header `d3d12.h` is not installed here.

## Work remaining before calling the rewrite complete

1. **Finish the command-lowering architecture.** The new replay representation and lifetime boundary are in use. The per-op lowering still delegates to existing draw and device handlers. Audit all recorded entry points, especially indirect mesh, render/depth views, enhanced barriers, copy/resolve, pipeline changes, reset/close, deferred releases, and abandoned recordings. Validate required ordering across graphics, compute, and upload work. Preserve address and lifetime contracts at every boundary.
2. **Finish the dependency and resource model.** The interval index is deployed in submission planning, with existing synchronization and queue semantics. The full command-to-resource graph, descriptor lifecycle, and allocation/upload scheduling remain incomplete. Profile CPU translation and upload preparation using the existing hitch logs before deciding which backpressure mechanism to replace. Avoid skipping a texture copy or descriptor publication to meet a frame-time budget.
3. **Investigate failed texture publication.** A code-reading lead, not a confirmed gameplay bug. In Host::mips_send, an Op::Shows candidate is currently added to the publication list even when the lookup that tries to create its host texture fails. In addition, failed source copies can leave later changes dependent on content that was never initialized. Design explicit success/failure outcomes for each staged texture change. Preserve the previous live texture and generation on failure. Audit waiting registry entries, chained mip copies, readback state and retirement fences before changing publication. Never substitute an uninitialized texture or release live resources based only on camera direction. Existing texture allocation can remember a failure in Hosted::texture, so a safe retry needs both allocation policy and ownership of the source payload.
4. **Finish the shader pipeline work.** Guest IR and some dataflow stages are rewritten, while most opcode lowering, ABI binding, DXIL emission and hardware-specific shader workarounds are existing code. Continue with measurable or correctness-critical areas. Verify register/linkage and cache handling across mesh and pixel stages. Do not reactivate retired foliage shader replacements just because a mesh draw failed. They were retired for concrete corruption issues.
5. **Resolve the disappearing trees with evidence.** The latest rewrite anticipates mesh PSOs at recording time. A follow-up capture still needs to classify incomplete PSOs as pending, permanently failed, or absent from the guest binding. If skips continue, associate the failure with the PSO key, mesh shader hash, and first-use timing. A failed translation needs repair at its source. A pending pipeline needs scheduling, not reuse of an incompatible PSO. If no skipped draws correlate with the disappearing model, follow GPU culling inputs, indirect counts, and LOD transitions. Leave tree tier and draw distance alone unless the user approves a measured visual tradeoff.
6. **Build and verify the actual release snapshot.** Run the compile checks on final HEAD. The app must remain compatible with the launcher and its labels. Existing task preference is to let the user launch the game. Keep in-game statements separate from successful compilation. Do not claim a complete rewrite, FPS gain, or solved vegetation while those claims remain unverified.

## Windows build and release steps when ready

Use PowerShell from C:\dev\guinness\repo. The usual packaging flow is to set $env:CI = 'true' and run powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-release.ps1 -NoInstall. CI mode avoids an interactive pnpm prompt. Targeted type-check command used in this rewrite: cargo check --release -p larp-gpu -p larp-shader --tests --locked. The local engine build command was cargo build --release --locked -p larp.

When the implementation is ready for Beta 5, update version fields and matching package lock entries from exact 0.4.0-beta.4 to 0.4.0-beta.5. Include workspace and launcher manifests, launcher package.json, Tauri config, launcher build label, engine overlay banner and historical entries only where intended. Add the new first entry to CHANGELOG.md, and write English release notes against the actual commit set. Do not use a loose version substitution on dependency versions. The stable-to-beta history contains earlier lockfile corruption from a broad substitution, already fixed on this branch.

The packaging script must produce dist\GuinnessLauncher-v0.4.0-beta.5-win64.zip and dist\SHA256SUMS.txt. Compare the locally computed SHA-256 with that file. Push the release branch and publish a GitHub Release tagged v0.4.0-beta.5 with both assets, --prerelease and --latest=false. Use --notes-file for the reviewed notes. Verify the uploaded ZIP digest, check the tag resolves to the build commit, and confirm the default latest release still resolves to v0.4.0-beta.1. The existing launcher should select Beta 5 only when Beta update channel is enabled.
