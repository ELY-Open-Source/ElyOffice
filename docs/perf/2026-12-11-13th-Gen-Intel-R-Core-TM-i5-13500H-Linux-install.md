# Benchmark 2026-12-11

Format: docs/perf/README.md.

```json
{
  "date": "2026-12-11",
  "machine": "13th-Gen-Intel-R-Core-TM-i5-13500H-Linux",
  "cpu": "13th Gen Intel(R) Core(TM) i5-13500H",
  "cores": "10",
  "memory_gb": 9,
  "gpu": "llvmpipe (LLVM 23.1.3, 256 bits)",
  "system": "Omarchy, kernel 7.2.15-1-omarchy",
  "fonts": 766,
  "version": "0.1.21",
  "kind": "install"
}
```

| PERF | Case | Runs | P50 ms | P95 ms | Target ms | Resident MB | Budget MB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PERF-01 | ElyDoc doc.docx first open after install | 1 | 750 | 750 ✓ | 3000 |  |  |
| PERF-01 | ElyTable sheet.xlsx first open after install | 1 | 503 | 503 ✓ | 3000 |  |  |
| PERF-01 | ElyShow deck.pptx first open after install | 1 | 970 | 970 ✓ | 3000 |  |  |

PERF-09 (Agent sessions) belongs to the second release.
Slower than the last record by over 30%:

- PERF-01 ElyTable sheet.xlsx first open after install: P50 374 → 503, P95 374 → 503 ms — One sample, not a slowdown: three more runs of firsts.py on the same install, 23:01 UTC, gave ElyTable 423, 260 and 251 ms. That spread (172 ms) is wider than the 129 ms difference. No idle engine was running: the 0.1.18 engines were stopped before the install, and their services start again at the next login.
