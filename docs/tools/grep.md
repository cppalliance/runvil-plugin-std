```lua
local counts = tools.call("std/grep", {
  pattern = "log.info", literal = true, ["-i"] = true,
  path = "/src", glob = "*.lua", output_mode = "count"
})
```

- **Count mode counts matching lines per file.** Two hits on one line count once. In Lua, quote flags with punctuation as shown above.
- In `content` mode, each absolute path heads a group of matches (`  N:text`) and context lines (`  N-text`). Line numbers are always on. The compatibility option `-n` accepts only `true` or `null`.
- Each page searches from the start. Use `offset` and `head_limit` together. The body cap excludes notes. Search also stops after reading 1 GiB.
- An unreadable root or invalid arguments raise in Lua and return error text to a model. Skipped entries include names with control characters, conflicts and policy denials.
