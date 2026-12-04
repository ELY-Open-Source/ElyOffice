# ElyPDF wheel scrolling 2026-12-04

AMD Ryzen 9 9950X3D 16-Core Processor, AMD Ryzen 9 9950X3D 16-Core Processor, Microsoft Windows 11 Pro for Workstations 10.0.26300. Steady: 60 notches 50 ms apart; flick: 150 notches 8 ms apart. Late is over 8.3 ms dirty to shown.

| PDF | Pass | Frames | Late | Dirty to shown p95 ms | Max ms | Wait to draw p95 | Draw end to shown p95 | Refresh ms | Stalls |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| images, 1000 pages | steady down | 142 (0 lost) | 118 | 17.6 | 18.2 | 15.6 | 0.1 | 16.7 | 0, max 0 |
| images, 1000 pages | steady up | 140 (0 lost) | 127 | 17.1 | 18.0 | 15.4 | 0.1 | 16.7 | 0, max 0 |
| images, 1000 pages | flick down | 154 (0 lost) | 154 | 16.9 | 18.7 | 15.7 | 0.1 | 16.7 | 0, max 0 |
| images, 1000 pages | flick up | 147 (0 lost) | 146 | 17.0 | 18.9 | 15.7 | 0.1 | 16.7 | 0, max 0 |
| text, 1000 pages | steady down | 133 (0 lost) | 119 | 16.8 | 17.4 | 15.4 | 0.1 | 16.7 | 0, max 0 |
| text, 1000 pages | steady up | 142 (0 lost) | 122 | 17.6 | 18.1 | 15.6 | 0.1 | 16.7 | 0, max 0 |
| text, 1000 pages | flick down | 156 (0 lost) | 153 | 17.0 | 17.8 | 15.6 | 0.1 | 16.7 | 0, max 0 |
| text, 1000 pages | flick up | 146 (0 lost) | 146 | 16.9 | 17.6 | 15.5 | 0.1 | 16.7 | 0, max 0 |
| vectors, 300 pages | steady down | 109 (0 lost) | 73 | 17.9 | 18.2 | 16.2 | 0.1 | 16.7 | 0, max 0 |
| vectors, 300 pages | steady up | 108 (0 lost) | 74 | 17.2 | 18.6 | 15.6 | 0.1 | 16.7 | 0, max 0 |
| vectors, 300 pages | flick down | 152 (0 lost) | 94 | 17.1 | 18.6 | 15.7 | 0.1 | 16.7 | 0, max 0 |
| vectors, 300 pages | flick up | 156 (0 lost) | 103 | 16.8 | 18.4 | 15.8 | 0.1 | 16.7 | 0, max 0 |

Problems:

- none
