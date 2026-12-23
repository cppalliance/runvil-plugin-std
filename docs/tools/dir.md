```lua
local tree = tools.call("std/dir", {
  target_directory = "/src", ignore_globs = { "target", "*.log" }
})
```

The walk collects entries breadth first and prints the tree depth first. Empty directories show `... no children found ...`. Ignore patterns are case-sensitive and prune matching directories. The byte cap excludes notes. Errors raise in Lua and return text to a model.
