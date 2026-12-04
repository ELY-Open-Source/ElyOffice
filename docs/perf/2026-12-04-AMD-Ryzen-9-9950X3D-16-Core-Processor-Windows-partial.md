# Benchmark 2026-12-04

Format: docs/perf/README.md.

```json
{
  "date": "2026-12-04",
  "machine": "AMD-Ryzen-9-9950X3D-16-Core-Processor-Windows",
  "cpu": "AMD Ryzen 9 9950X3D 16-Core Processor",
  "cores": "32",
  "memory_gb": 93,
  "gpu": "AMD Radeon(TM) Graphics, NVIDIA GeForce RTX 4090",
  "system": "Microsoft Windows 11 Pro for Workstations 10.0.26300",
  "fonts": 895,
  "version": "0.1.18",
  "partial": true,
  "builds": {
    "ely-doc": "fce3cca1545a82a2",
    "ely-table": "ad5169fff89b3fc1",
    "ely-show": "a0769a91a5fce8c6",
    "ely-pdf": "fce54218366f3b70",
    "ely-mail": "b61ec545a8acad81",
    "ely-tree": "d82ec74489657c59",
    "ely-mark": "c038d3550a455589"
  },
  "samples": {
    "doc.docx": "e994ed07147811d57231bfdf44dc711bd1cf0ff74a6b76f4bf2564637893e994",
    "sheet.xlsx": "9e2cbe2526a4da1c641db1fb0f36ba4d5cc5c4377eb6a933770a5115c977e864",
    "pages.pdf": "d9852531dbbd3699642398c2b454246a361c92ddad5f7dc7483af371f9ce40cb",
    "notes.md": "28e15bd4ecd655e20f01f7eb93fe84a5f60cf7bb298e3744756d670db762d95c",
    "spytm_combo_dashboard.xlsx": "983441fdf85403fc41750072f9769b842417d04e3acb0e6e4ec07ba31868e394",
    "spytm_combo_heavy.xlsx": "8a0c76aeb3fd6dda129bce7a5f3801d287bd1e73a896c1656a03e5601a63a623",
    "spytm_combo_international.xlsx": "b25903e36703c48fd4a5ea609fd63fb67abe17fc37b3194cbad1444186fabf7b",
    "spytm_combo_large_dataset.xlsx": "481d44ceb442aed78d1c4779d15e95da8d634ce2ba4faa3ded6ef415145ff382",
    "repo": "1ad0662eea314739d0b85ae5ae9258620d271c75"
  },
  "mails": 100000,
  "void": []
}
```

| PERF | Case | Runs | P50 ms | P95 ms | Target ms | Resident MB | Budget MB |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PERF-02 | ElyTable key to tile | 30 | 12 | 20 ✓ | 100 |  |  |
| PERF-02 | ElyTable main thread busy >100 ms: 0 times | 1 | 0 | 0 | 100 |  |  |
| PERF-02 | ElyTable timers late >100 ms while starved: 0 times | 1 | 0 | 0 | 100 |  |  |
| PERF-02 | ElyPDF key to frame | 30 | 9 | 16 ✓ | 100 |  |  |
| PERF-02 | ElyPDF main thread busy >100 ms: 0 times | 1 | 0 | 0 | 100 |  |  |
| PERF-02 | ElyPDF timers late >100 ms while starved: 0 times | 1 | 0 | 0 | 100 |  |  |
| PERF-04 | ElyTable sheet.xlsx | 30 | 700 | 1012 ✓ | 5000 | 324 |  |
| PERF-04 | ElyTable spytm_combo_dashboard.xlsx | 30 | 659 | 775 ✓ | 5000 | 325 |  |
| PERF-04 | ElyTable spytm_combo_heavy.xlsx | 30 | 1235 | 1494 ✓ | 5000 | 400 |  |
| PERF-04 | ElyTable spytm_combo_international.xlsx | 30 | 848 | 998 ✓ | 5000 | 354 |  |
| PERF-04 | ElyTable spytm_combo_large_dataset.xlsx | 30 | 1996 | 2185 ✓ | 5000 | 365 |  |
| PERF-05 | ElyPDF pages.pdf | 30 | 359 | 527 ✓ | 3000 | 117 |  |

PERF-09 (Agent sessions) belongs to the second release.
