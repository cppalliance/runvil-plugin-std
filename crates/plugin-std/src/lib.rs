//! `plugin-std` - the `std` Plugin. It inserts one Pack, `runvil/std`,
//! which gives a run the standard file tools a coding agent needs: read,
//! write, string replace, delete, glob, grep, and list directory.
//!
//! The Pack's id is `std`, and a run holds all of its tools unless it
//! declares another vendor's `std`:
//!
//! | Lua id | Name the model calls |
//! |---|---|
//! | `std/read` | `Read` |
//! | `std/write` | `Write` |
//! | `std/replace` | `StrReplace` |
//! | `std/rm` | `Delete` |
//! | `std/glob` | `Glob` |
//! | `std/grep` | `Grep` |
//! | `std/dir` | `ListDir` |
//!
//! A script calls a tool by its Lua id, `tools.call("std/read", { path =
//! "/notes.md" })`, and offers it to the model with `tools.offer("std")`
//! or `tools.offer("std/read")`. The model then calls it by its wire name,
//! `Read`. Each wire name is Cursor's name for the same tool, except
//! `ListDir`, which is this Pack's own.
//!
//! The Pack has no prelude, so declaring it, as in `uses: [std]`, only
//! makes it required. It takes no configuration.
//!
//! `cargo build -p plugin-std --release` writes `plugin_std.dll` on
//! Windows, `libplugin_std.so` on Linux, and `libplugin_std.dylib` on
//! macOS to `target/release`; that one file is what goes in a Host's
//! Plugin directory.
//!
//! # The definitions
//!
//! Each tool's wire name, description, and parameter schema live in a
//! JSON file under `schemas/`, embedded at build time. The files start
//! from Cursor's definitions of the same tools, so a model that knows
//! Cursor's tools knows these names and most of these parameters. Where
//! Cursor's text describes behavior this Pack does not have, the text is
//! edited, and `schemas/EDITS.md` lists every such edit. ListDir's
//! definition is this crate's own, because Cursor's counterpart is
//! deprecated, and the same file says so.
//!
//! # This build
//!
//! All seven tools return trusted output. On `Caller::Model`, domain and
//! argument errors return as plain trusted text so the model can recover
//! without tripping a tool-call failure; on `Caller::Script`, they return
//! a structured [`ToolError`](runvil_plugin_sdk::ToolError).
//!
//! Read is real. It returns a window of a text file's lines (and converts
//! `.pdf` files to Markdown via `pdfmd`), with a
//! six-wide line number on every 10th line (and on the starting line when
//! `offset` is past line 1), and it refuses a directory, a file over
//! 16 MiB, and binary data other than `.pdf`. A read that stops early ends
//! with a line that names the offset to continue from.
//!
//! ListDir is real. It returns a bullet tree of a directory, listed breadth
//! first, with a trailing `/` on each directory, files and directories in
//! one byte-ordered list, and every entry named `.git` skipped. A link is
//! listed and not entered, and an `ignore_globs` pattern leaves out what
//! it matches at any depth. The tree holds at most 15,000 bytes of lines,
//! and a listing that reaches that says so. An entry whose name holds a
//! control character is left out and counted, as Grep does, so no name
//! can forge a line of the tree.
//!
//! Glob is real. It walks `target_directory` (defaulting to `/`) depth
//! first in the shared path order, skips `.git`, matches `glob_pattern`,
//! and stops at 15,000 bytes.
//!
//! Grep is real. It searches the files under a path with a Rust regular
//! expression, in path order, and prints each matching line as `N:text`
//! with optional context lines as `N-text`, where `N` is the line number
//! Read shows. The lines stop at 15,000 bytes, with the notes under them
//! not counted, a call with an `offset` pages through the same result,
//! and a binary file, a link, an over-size file, and an entry that cannot
//! be read are skipped and counted, never a failure. A search ends its
//! step every 32 files or directories, so a cancel or a stop can drop it
//! between two steps.
//!
//! Write is real. It makes a file, or replaces the whole contents of one,
//! with one write, and the Host makes each directory on the way to the
//! file. It reads nothing first, so what was at the path is gone. It
//! refuses contents over 16 MiB, the most one write takes. Its answer is
//! the count of bytes written in fixed text.
//!
//! StrReplace is real. It reads a file as Read does, with the same
//! refusals of a directory, a special file, and a file over 16 MiB, and
//! it writes the file back with one text in place of another. The file
//! must hold UTF-8, and nothing outside the matches changes. The text to
//! replace must occur exactly once, unless `replace_all` is set, and a
//! failure states how many times it occurs. The edit is a read and then a
//! write, so a change that another task makes to the file between the two
//! is lost. Its answer is the count of replacements in fixed text.
//!
//! Delete is real. It asks what the path names and then asks for its
//! removal. It refuses a directory with a sentence, and it fails on a
//! path where nothing is. The delete is a stat and then a removal, so a
//! directory with no entries that another task puts at the path between
//! the two is removed. A link goes as a link, so what it leads to stays.
//! Its answer is fixed text.
//!
//! # Where the file access goes
//!
//! Every filesystem operation a tool performs goes through its
//! [`ToolCall`](runvil_plugin_sdk::ToolCall), never the disk directly.
//! Each one ends the step of its call: the Host performs the operation
//! under the run's policy, and a later step goes on with the answer. So
//! an operation the policy denies fails without the Pack deciding
//! anything. A tool reports the
//! [`FileError`](runvil_plugin_sdk::FileError) for the path its call
//! names as a tool error the model can read. Below that path, ListDir
//! fails the same way on a directory that is there and cannot be listed,
//! and Grep skips the entry and counts it.
//!
//! A tool that changes files says so to the Host, as Write, StrReplace,
//! and Delete do. The Host runs a call of such a tool by itself among the
//! calls of one model reply, after the calls the reply lists before it,
//! so two changes of one reply happen in the order the reply lists them.
//!
//! Shell is deliberately absent. An in-process shell over the same
//! filesystem is a separate Pack, so a run that wants one declares it.
//!
//! ## Invariants
//!
//! - Depends on `runvil-plugin-sdk` and outside libraries alone, and
//!   writes no `unsafe`.
//! - The `dll` feature exports `runvil_plugin`. A Host that links the
//!   crate in turns the feature off and hands
//!   `runvil_plugin_sdk::entry::<Std>` to the Harness.
//! - The crate names no async runtime and no filesystem of its own. Every
//!   operation reaches files through the call's `ToolCall`.
//! - Production code keeps nothing in a `static`. The Plugin instance
//!   owns the parsed definitions, so an unload frees them.
//! - The source of each tool sits in its own module, named after the last
//!   segment of the tool's Lua id. A stub has no module.
//! - A tool's wire name, description, and parameter schema come from its
//!   JSON file. The one change made at build time fills the `{...}`
//!   placeholders of a description from the constants the code enforces.
//!   `schemas/EDITS.md` lists how each file differs from Cursor's
//!   definition, and a test holds every wire name in place.
//! - A call whose arguments the schema refuses is an
//!   [`InvalidArguments`](runvil_plugin_sdk::ToolErrorKind::InvalidArguments)
//!   failure that names the parameter. No other outcome reports the
//!   arguments, so a model can tell a bad call from a missing
//!   implementation.
//! - A key the schema does not declare is refused by name, with the
//!   parameters listed, by every tool. Grep alone accepts `-n` when it is
//!   `true` (or `null`), because Cursor's definition once declared it.
//! - A tool that changes files is flagged with
//!   [`ToolInfo::with_changes_files`](runvil_plugin_sdk::ToolInfo::with_changes_files),
//!   and a test holds the flags in place.

mod check;
mod dir;
#[cfg(test)]
mod fake;
mod glob;
mod grep;
mod matcher;
mod order;
mod pack;
mod read;
mod refusal;
mod replace;
mod rm;
mod source;
mod spec;
mod text;
mod write;

use std::sync::Arc;

use runvil_plugin_sdk::{Pack, PackInfo, Plugin, Refusal};

use crate::spec::Definition;

/// The Plugin instance the Host holds while the Plugin is loaded. It
/// holds the tools' definitions, parsed once when the Plugin loads, which
/// every run shares. Nothing else is shared between runs, and nothing
/// outlives the instance.
#[derive(Debug)]
pub struct Std {
    definitions: Arc<[Definition]>,
}

impl Plugin for Std {
    const NAME: &'static str = "std";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const PACKS: &'static [PackInfo] = &[pack::INFO];

    /// Parses the embedded definitions. A definition that does not parse,
    /// which can only happen after an edit, refuses the load and names
    /// its tool.
    fn load() -> Result<Std, Refusal> {
        let definitions = spec::load().map_err(|error| Refusal::new(error.message()))?;
        Ok(Std {
            definitions: definitions.into(),
        })
    }

    fn new_pack(&self, _pack: &str) -> Result<Box<dyn Pack>, Refusal> {
        Ok(Box::new(pack::StdPack::new(Arc::clone(&self.definitions))))
    }

    fn tool_help(&self, pack: &str, tool: &str) -> &str {
        if pack != pack::INFO.name {
            return "";
        }
        match tool {
            "read" => HELP_READ,
            "write" => HELP_WRITE,
            "replace" => HELP_REPLACE,
            "rm" => HELP_RM,
            "glob" => HELP_GLOB,
            "grep" => HELP_GREP,
            "dir" => HELP_DIR,
            _ => "",
        }
    }
}

/// Prompt-authoring notes for `std/read` (`Read`).
const HELP_READ: &str = "\
- Lua call: `tools.call(\"std/read\", { path = \"/notes.md\" })` (wire name `Read`).
- Caller errors: `Caller::Script` receives a structured `ToolError` on argument or domain failures; `Caller::Model` receives plain trusted error text so the model can recover.
- Line numbers: every 10th line is prefixed with a 6-wide right-aligned `LINE_NUMBER|` (for example `    10|tenth line`); lines between multiples of 10 have no prefix, including the starting line of a windowed read unless it is a multiple of 10. Omitted lines before or after a window appear as `... N line(s) not shown ...`. Empty files return `File is empty.`.
- Pagination: `offset` is 1-based (`0` starts at line 1; negative counts back from the end, so `-1` is the last line), and `limit` must be at least 1. An `offset` past the end fails.
- Limits: refuses files over 16 MiB (16,777,216 bytes). When the selected window exceeds 100,000 raw characters (before prefixes or markers), returns trusted text with the file's byte size and asks for `offset` and `limit` or `grep`.
- PDF and encodings: PDF files are converted to Markdown automatically via `pdfmd` under the same 16 MiB and 100,000 character limits (encrypted or image-only PDFs with no extractable text fail). Other binary files and blocked binary extensions are refused; UTF-16 BOM decoding and lossy UTF-8 replacement append a `[Note: ...]` line.";

/// Prompt-authoring notes for `std/write` (`Write`).
const HELP_WRITE: &str = "\
- Lua call: `tools.call(\"std/write\", { path = \"/out.txt\", contents = \"hello\\n\" })` (wire name `Write`, `changes_files`).
- Serialization: marked `changes_files`, so the Host runs each call by itself in reply order among the calls of one model reply.
- Overwrite behavior: creates missing parent directories automatically and writes the entire file in one request without reading or statting the path first, replacing any prior contents. Refuses directories.
- Limit: `contents` is capped at 16 MiB (16,777,216 bytes, `RV_MAX_WRITE`); larger payloads fail before calling the Host.
- Output and errors: returns trusted text `Wrote N byte(s).`. `Caller::Script` receives a structured `ToolError` on argument or Host failures; `Caller::Model` receives plain trusted error text.";

/// Prompt-authoring notes for `std/replace` (`StrReplace`).
const HELP_REPLACE: &str = "\
- Lua call: `tools.call(\"std/replace\", { path = \"/a.txt\", old_string = \"a\", new_string = \"b\" })` (wire name `StrReplace`, `changes_files`).
- Serialization: marked `changes_files`, so the Host runs each call by itself in reply order among the calls of one model reply.
- Matching: `old_string` must be non-empty and differ from `new_string`. Unless `replace_all` is `true`, `old_string` must occur exactly once (overlapping occurrences also fail) and a failure reports how many times it occurred. With `replace_all` set to `true`, non-overlapping occurrences are replaced from the start and at least one match is required.
- File rules and limits: edits UTF-8 files up to 16 MiB (16,777,216 bytes), preserving byte order marks and line endings outside matches. Refuses directories, special files, non-UTF-8 files, and edits whose result would exceed 16 MiB.
- Concurrency and output: performs a read followed by a full-file write, so a change made by another task between the two is lost. Returns trusted text `Made N replacement(s).`. `Caller::Script` receives a structured `ToolError` on failures; `Caller::Model` receives plain trusted error text.";

/// Prompt-authoring notes for `std/rm` (`Delete`).
const HELP_RM: &str = "\
- Lua call: `tools.call(\"std/rm\", { path = \"/tmp.txt\" })` (wire name `Delete`, `changes_files`).
- Serialization: marked `changes_files`, so the Host runs each call by itself in reply order among the calls of one model reply.
- Removal rules: stats `path` first and refuses directories; fails when nothing exists at `path`. Deletes symbolic links as links without touching their targets. Because stat and remove are separate Host requests, an empty directory placed at `path` between them can be removed.
- Output and errors: returns trusted text `Deleted the file.` or `Deleted the link. What it leads to stays.`. `Caller::Script` receives a structured `ToolError` on failures; `Caller::Model` receives plain trusted error text.";

/// Prompt-authoring notes for `std/glob` (`Glob`).
const HELP_GLOB: &str = "\
- Lua call: `tools.call(\"std/glob\", { glob_pattern = \"*.rs\" })` (wire name `Glob`).
- Traversal: `target_directory` defaults to `/` when omitted or empty. Walks depth-first in deterministic byte order (directories sorted with a trailing `/`), skips `.git`, omits names containing control characters, and does not descend into symbolic links below the root.
- Pattern grammar: case-sensitive with only `*` and `**` special (no backslashes, alternation, or character classes). Patterns without a leading `/` match at any depth; patterns starting with `/` match from `/`.
- Output and errors: returns newline-separated absolute paths, or `No files matched.`. Stops at 15,000 bytes with a truncation notice. `Caller::Script` receives a structured `ToolError` on failures; `Caller::Model` receives plain trusted error text.";

/// Prompt-authoring notes for `std/grep` (`Grep`).
const HELP_GREP: &str = "\
- Lua call: `tools.call(\"std/grep\", { pattern = \"fn main\" })` (wire name `Grep`).
- Pattern syntax: uses Rust `regex` syntax (no look-around or back-references); set `literal` to `true` for plain-text search, `-i` for case-insensitive matching, and `multiline` to match across lines. Accepts undeclared `-n` only when `true` or `null` (line numbers are always shown) and refuses other undeclared keys.
- Output and pagination: in `content` mode, lines print under each absolute path as `  N:text` for matches and `  N-text` for context (`-A`, `-B`, `-C`), where `N` matches Read's line numbers. Output body stops at 15,000 bytes (notes excluded); every call searches from the start in deterministic byte-ordered depth-first path order, so pass `offset` (and `head_limit`) to page.
- Skips and limits: skips `.git` (no `.gitignore` rules apply); skips and counts binary files, files over 16 MiB, symbolic links below the root, control-character names, conflicts, policy denials, and unreadable entries without failing the search. Stops after 100,000 files considered or 1 GiB read.
- Errors: `Caller::Script` receives a structured `ToolError` on invalid arguments or an unreadable root; `Caller::Model` receives plain trusted error text.";

/// Prompt-authoring notes for `std/dir` (`ListDir`).
const HELP_DIR: &str = "\
- Lua call: `tools.call(\"std/dir\", { target_directory = \"/src\" })` (wire name `ListDir`).
- Tree format and order: walks breadth-first and prints a depth-first bullet tree indented 2 spaces per level (`- name`), with a trailing `/` on directories. Files and directories share one byte-ordered list (with `/` appended to directory names before sorting). Empty directories print `... no children found ...`.
- Skips and `ignore_globs`: skips `.git` (other dotfiles are listed), lists symbolic links without entering them, and omits entries whose names contain control characters (counting them in a trailing note). `ignore_globs` matches case-sensitively with only `*` and `**` special (no leading `/` matches at any depth; leading `/` matches full path from `/`), and ignored directories are not entered.
- Output cap and errors: caps tree lines at 15,000 bytes (notes excluded); when truncated, unexpanded directories end with `...` and a trailing note suggests narrowing `target_directory` or adding `ignore_globs`. `Caller::Script` receives a structured `ToolError` on failures; `Caller::Model` receives plain trusted error text.";

#[cfg(feature = "dll")]
runvil_plugin_sdk::export_plugin!(Std);

#[cfg(test)]
mod tests {
    use runvil_plugin_sdk::Plugin;
    use runvil_plugin_sdk::sys::{RV_MAX_HELP, RV_OK};
    use runvil_plugin_sdk::testing;

    use super::Std;

    #[test]
    fn the_plugin_loads_as_std_at_its_version_and_unloads() {
        let loaded = testing::load::<Std>().unwrap();
        assert_eq!(loaded.name(), "std");
        assert_eq!(loaded.version(), env!("CARGO_PKG_VERSION"));
        assert_eq!(loaded.unload(), RV_OK);
    }

    #[test]
    fn the_plugin_inserts_the_one_pack_runvil_std() {
        let loaded = testing::load::<Std>().unwrap();
        let packs: Vec<(&str, &str)> = loaded
            .packs()
            .iter()
            .map(|pack| (pack.name.as_str(), pack.description.as_str()))
            .collect();
        assert_eq!(
            packs,
            [("runvil/std", "Read, write, search, and delete files")]
        );
    }

    #[test]
    fn pack_help_is_empty_and_tool_help_covers_all_seven_tools() {
        let loaded = testing::load::<Std>().unwrap();
        assert_eq!(loaded.pack_help("runvil/std").unwrap(), "");
        for tool in ["read", "write", "replace", "rm", "glob", "grep", "dir"] {
            let help = loaded.tool_help("runvil/std", tool).unwrap();
            assert!(!help.is_empty(), "tool_help for {tool} must not be empty");
            assert!(
                help.len() <= RV_MAX_HELP,
                "tool_help for {tool} exceeds RV_MAX_HELP"
            );
        }
        assert_eq!(loaded.tool_help("runvil/std", "unknown").unwrap(), "");

        let plugin = Std::load().unwrap();
        assert_eq!(plugin.tool_help("other/pack", "read"), "");
        assert_eq!(plugin.tool_help("runvil/std", "unknown"), "");
    }
}
