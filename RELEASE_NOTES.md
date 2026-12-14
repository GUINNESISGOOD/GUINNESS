# Guinness v0.2.1

## Changes by commit

### eb5af51 - Keep async compute active by default

- Keep the game's built-in five render-recording workers when async compute is active, so the game queue is not disabled just to add recording workers.
- Preserve explicit worker settings. Extra workers remain available when async compute is disabled.
