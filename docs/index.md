# HTML diff

Compare two HTML revisions and mark added and removed text with `<ins>` and `<del>`, using the matching rules of the PHP package ssddanbrown/htmldiff.

Use the Laravel for Rust service for application defaults, or use the core crate without a framework.
The diff preserves markup and is not an HTML sanitizer.

## Start

| If you want to… | Read |
| --- | --- |
| Install the crate, generate your first diff, group dates or register `HtmlDiffServiceProvider` | [Getting started](getting-started.md) |

## Cookbook

| If you want to… | Read |
| --- | --- |
| Copy tested recipes for CSS styling, block expressions, whitespace options, Laravel defaults, `Limits` and `WordSplitter` | [Cookbook](cookbook.md) |

## Operations and migration

| If you want to… | Read |
| --- | --- |
| Configure resource budgets and sanitize untrusted revision diffs | [Security and limits](security.md) |
| Look up every `HtmlDiffError` variant and fix regex, overlap, budget or Unicode issues | [Troubleshooting](troubleshooting.md) |
| Replace PHP `ssddanbrown/htmldiff` calls and review deliberate differences | [Migrating from PHP](migrating-from-php.md) |

Community package, not affiliated with Laravel.
