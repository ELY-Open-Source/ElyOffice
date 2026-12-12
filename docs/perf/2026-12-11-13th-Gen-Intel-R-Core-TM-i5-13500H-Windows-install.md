# Benchmark 2026-12-11

Format: docs/perf/README.md.

```json
{
  "date": "2026-12-11",
  "machine": "13th-Gen-Intel-R-Core-TM-i5-13500H-Windows",
  "cpu": "13th Gen Intel(R) Core(TM) i5-13500H",
  "cores": "8",
  "memory_gb": 23,
  "gpu": "Red Hat VirtIO GPU DOD controller",
  "system": "Microsoft Windows 11 Pro 10.0.26200",
  "fonts": 543,
  "version": "0.1.21",
  "kind": "install"
}
```

| PERF | Case | Runs | P50 ms | P95 ms | Target ms | Resident MB | Budget MB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PERF-01 | ElyDoc doc.docx first open after install | 1 | 4409 | 4409 ✗ | 3000 |  |  |
| PERF-01 | ElyTable sheet.xlsx first open after install | 1 | 535 | 535 ✓ | 3000 |  |  |
| PERF-01 | ElyShow deck.pptx first open after install | 1 | 2814 | 2814 ✓ | 3000 |  |  |

PERF-09 (Agent sessions) belongs to the second release.

Microsoft Office, to a window titled with the file; recorded, not gated:

- WINWORD.EXE doc.docx: 6266 ms
- EXCEL.EXE sheet.xlsx: 2125 ms
- POWERPNT.EXE deck.pptx: 2765 ms

Slower than the last record by over 30%:

- PERF-01 ElyDoc doc.docx first open after install: P50 1965 → 4409, P95 1965 → 4409 ms — The first run was the first open on a cold system right after the install: Word was slow too (6266 ms, against 3656 in the last record), and this VM shares its host with Omarchy, which was running another session's timing job. Three more runs of firsts.py on the same install (00:42–00:44 UTC) gave ElyDoc 1574, 2197 and 2200, ElyShow 1990, 2010 and 2124 ms, with Word at 1391, 1485 and 1563 ms. All are within 30% of the last record.
- PERF-01 ElyShow deck.pptx first open after install: P50 1886 → 2814, P95 1886 → 2814 ms — The first run was the first open on a cold system right after the install: Word was slow too (6266 ms, against 3656 in the last record), and this VM shares its host with Omarchy, which was running another session's timing job. Three more runs of firsts.py on the same install (00:42–00:44 UTC) gave ElyDoc 1574, 2197 and 2200, ElyShow 1990, 2010 and 2124 ms, with Word at 1391, 1485 and 1563 ms. All are within 30% of the last record.
