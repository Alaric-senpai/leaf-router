# Security

## Reporting a vulnerability

Please report suspected vulnerabilities privately to the maintainers rather
than opening a public issue. Include the affected crate and version, a
minimal reproduction, and the impact you observed.

## Scope notes

Leaf Router parses untrusted path and search-param strings (initial paths,
deep links, history entries restored between runs). `parse`,
normalisation, and `SearchParams` must never panic on arbitrary input and
must enforce length/segment caps. The build-time scanner must reject path
traversal outside the routes directory and non-UTF-8 file names.

There are no hard-coded secrets, network endpoints, or telemetry in this
project; if you find any, treat it as a vulnerability report.
