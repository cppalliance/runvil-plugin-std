```lua
local paths = tools.call("std/glob", { glob_pattern = "*.rs" })
```

- An omitted or empty `target_directory` starts at `/`. Patterns are case-sensitive. Only `*` and `**` are special. A leading slash anchors the pattern at `/`, otherwise it matches at any depth.
- The walk visits paths depth first in byte order, sorting directories with a trailing slash. It skips `.git` and names with control characters and never follows links below the root.
- Results are absolute paths, one per line, or `No files matched.` A notice marks truncation at 15,000 bytes. Errors raise in Lua and return text to a model.
