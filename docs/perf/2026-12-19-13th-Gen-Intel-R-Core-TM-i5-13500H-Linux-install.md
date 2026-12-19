# Benchmark 2026-12-19

Format: docs/perf/README.md.

```json
{
  "date": "2026-12-19",
  "machine": "13th-Gen-Intel-R-Core-TM-i5-13500H-Linux",
  "cpu": "13th Gen Intel(R) Core(TM) i5-13500H",
  "cores": "10",
  "memory_gb": 9,
  "gpu": "llvmpipe (LLVM 23.1.3, 256 bits)",
  "system": "Omarchy, kernel 7.2.15-1-omarchy",
  "fonts": 766,
  "version": "0.1.22",
  "kind": "install"
}
```

| PERF | Case | Runs | P50 ms | P95 ms | Target ms | Resident MB | Budget MB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PERF-01 | ElyDoc doc.docx first open after install | 1 | 971 | 971 ✓ | 3000 |  |  |
| PERF-01 | ElyTable sheet.xlsx first open after install | 1 | 683 | 683 ✓ | 3000 |  |  |
| PERF-01 | ElyShow deck.pptx first open after install | 1 | 1108 | 1108 ✓ | 3000 |  |  |

PERF-09 (Agent sessions) belongs to the second release.
Slower than the last record by over 30%:

- PERF-01 ElyTable sheet.xlsx first open after install: P50 503 → 683, P95 503 → 683 ms — One sample, not a slowdown: three more runs of firsts.py on the same install, 06:55–06:56 UTC, gave ElyTable 451, 404 and 441 ms, all within 30% of 503. No idle ElyTable engine was running in any of the four: the 0.1.21 engines were stopped before the install, and their services start again at the next login. The timed run began 11 s after pacman finished.
