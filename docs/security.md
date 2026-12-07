# Security and limits

The diff engine limits input and matching work, but preserves HTML tags and attributes from both revisions. Only display the result after applying your HTML policy.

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
| Compiled regex size | 1 MiB per expression |
| Regex DFA cache | 1 MiB per expression |
| Candidate comparisons | 10,000,000 per build |

On `WorkBudgetExceeded`, no partial diff is returned. Split large or repetitive revisions into
smaller sections or offer a view without a diff. The comparison budget counts examined occurrences,
not elapsed time. It does not impose a deadline for regex matching or tokenization. Reserve
`Limits::unlimited()` for trusted input.

Report vulnerabilities using the [security policy](../SECURITY.md).
