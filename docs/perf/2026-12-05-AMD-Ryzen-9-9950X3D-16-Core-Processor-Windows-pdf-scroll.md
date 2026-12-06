# ElyPDF wheel scrolling 2026-12-05

AMD Ryzen 9 9950X3D 16-Core Processor, AMD Ryzen 9 9950X3D 16-Core Processor, Microsoft Windows 11 Pro for Workstations 10.0.26300. Steady: 60 notches 50 ms apart; flick: 150 notches 8 ms apart. Late is over 8.3 ms dirty to shown.

| PDF | Pass | Frames | Late | Dirty to shown p95 ms | Max ms | Wait to draw p95 | Draw end to shown p95 | Refresh ms | Stalls |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| images, 1000 pages | steady down | 207 (0 lost) | 192 | 17.5 | 19.7 | 15.5 | 0.2 | 16.7 | 0, max 0 |
| images, 1000 pages | steady up | 197 (0 lost) | 188 | 17.4 | 20.2 | 15.0 | 0.1 | 16.7 | 0, max 0 |
| images, 1000 pages | flick down | 165 (0 lost) | 164 | 17.0 | 18.0 | 15.0 | 0.1 | 16.7 | 0, max 0 |
| images, 1000 pages | flick up | 154 (0 lost) | 153 | 17.0 | 18.4 | 15.1 | 0.1 | 16.7 | 0, max 0 |
| text, 1000 pages | steady down | 203 (0 lost) | 198 | 16.9 | 19.0 | 14.9 | 0.1 | 16.7 | 0, max 0 |
| text, 1000 pages | steady up | 198 (0 lost) | 188 | 16.8 | 18.7 | 14.7 | 0.1 | 16.7 | 0, max 0 |
| text, 1000 pages | flick down | 153 (0 lost) | 152 | 17.1 | 18.3 | 15.1 | 0.1 | 16.7 | 0, max 0 |
| text, 1000 pages | flick up | 151 (0 lost) | 150 | 17.0 | 19.9 | 14.8 | 0.2 | 16.7 | 0, max 0 |
| vectors, 300 pages | steady down | 121 (0 lost) | 85 | 17.8 | 19.1 | 16.0 | 0.1 | 16.7 | 0, max 0 |
| vectors, 300 pages | steady up | 110 (0 lost) | 64 | 17.6 | 18.3 | 15.9 | 0.1 | 16.7 | 0, max 0 |
| vectors, 300 pages | flick down | 158 (0 lost) | 121 | 17.6 | 18.4 | 15.5 | 0.2 | 16.7 | 0, max 0 |
| vectors, 300 pages | flick up | 155 (0 lost) | 113 | 17.0 | 18.1 | 15.3 | 0.1 | 16.7 | 0, max 0 |

Problems:

- none
