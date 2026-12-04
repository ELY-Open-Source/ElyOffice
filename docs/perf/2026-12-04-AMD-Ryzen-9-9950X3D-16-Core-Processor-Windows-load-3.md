# PERF-10 load 2026-12-04, 3 documents per app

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
  "docs": 3,
  "big every": 1,
  "rounds": 3,
  "keys": 60,
  "builds": {
    "ely-table": "5d0e8a361a5727af",
    "ely-lok-worker": "f7af9677d063c44f"
  },
  "lok": "engines/"
}
```

| App | Open all ms | Open one more ms | Memory MB open / edited | Free GB, lowest | Keys idle: P50 / P95 / max ms | Frames idle: over 8.3 ms / all, dirty to shown | Stalls idle | Keys editing: P50 / P95 / max ms | Frames editing | Stalls editing | Command edit P50 / P95 ms | Save P50 / max ms | Stalls whole run |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ElyTable | 1834 | 314 | 407 / 390 | 50 | 60: 12 / 22 / 23 | 111/124, p95 ≤17.0, max 21.1 | 0 | 60: 14 / 23 / 30 | 118/131, p95 ≤19.8, max 20.6 | 0 | 356 / 525 | 902 / 1354 | 0, max 0 |

Problems:

- none
