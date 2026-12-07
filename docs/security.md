# Security and limits

Bound HTML diff inputs and matching work, and sanitize output before displaying untrusted revisions.

## Filter the final HTML

If either revision can contain untrusted HTML, filter the resulting diff with
[laravel-rust-purifier](https://oss.bowerbird.si/purifier/) before rendering it. Configure the filter
to allow the `ins` and `del` elements and the diff classes you need. Treat removed content as
untrusted too. It is still present in the generated HTML.

## Bound work

| Limit | Default |
| --- | --- |
| Input bytes | 4 MiB per revision |
| Tokens | 500,000 per revision |
| Block expression count | 64 |
| Raw block expression bytes | 4 KiB per expression |
| Compiled regex size | 1 MiB per expression |
| Regex DFA cache | 1 MiB per expression |
| Candidate comparisons | 10,000,000 per build |

`max_block_expression_bytes` caps the raw pattern, including delimiters and flags, before parsing
or compilation. During tokenization, `Regex::find_iter` runs before the matcher comparison counter.
It can take quadratic time in the input length on adversarial patterns. Use trusted configuration
for block expressions. If you accept user-supplied patterns, set a tight `max_input_bytes` limit.

`max_match_comparisons` counts candidate occurrence checks in `MatchFinder::find_match`. It does
not meter regex scanning, window-index construction, or elapsed time. On `WorkBudgetExceeded`,
no partial diff is returned. Split large or repetitive revisions into smaller sections or offer a
view without a diff. Reserve `Limits::unlimited()` for trusted input.

Report vulnerabilities using the [security policy](../SECURITY.md).

## Next steps

- Look up every `HtmlDiffError` limit variant in [Troubleshooting](troubleshooting.md).
- Copy bounded diff and fallback patterns from the [Cookbook](cookbook.md).
