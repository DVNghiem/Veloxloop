# Veloxloop Benchmarks

Run at: Sat 21 Mar 2026, 12:14  
Environment: Linux x86_64 (CPUs: 8)  
Python version: 3.13  
Veloxloop version: 0.2.0  

## Raw Sockets

TCP echo server with raw sockets comparison.


### Overview (1 concurrent connection)
| Loop | 1KB rps | 10KB rps | 100KB rps |
| --- | --- | --- | --- |
| **veloxloop** | 56,399 | 44,896 | 18,650 |
| **asyncio** | 41,388 | 36,402 | 18,324 |
| **uvloop** | 45,646 | 43,136 | 17,735 |

### 1KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 56,399.1 | 0.016ms | 0.037ms | 0.010ms | 3.200ms |
| **asyncio** | 41,388.0 | 0.023ms | 0.050ms | 0.010ms | 2.040ms |
| **uvloop** | 45,646.4 | 0.022ms | 0.044ms | 0.010ms | 1.970ms |

### 10KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 44,895.9 | 0.022ms | 0.040ms | 0.010ms | 3.610ms |
| **asyncio** | 36,402.3 | 0.026ms | 0.052ms | 0.010ms | 2.540ms |
| **uvloop** | 43,136.0 | 0.022ms | 0.040ms | 0.020ms | 0.910ms |

### 100KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 18,650.2 | 0.053ms | 0.079ms | 0.040ms | 3.520ms |
| **asyncio** | 18,323.9 | 0.053ms | 0.121ms | 0.030ms | 2.150ms |
| **uvloop** | 17,735.4 | 0.055ms | 0.092ms | 0.040ms | 2.020ms |


## Streams

TCP echo server with `asyncio` streams comparison.


### Overview (1 concurrent connection)
| Loop | 1KB rps | 10KB rps | 100KB rps |
| --- | --- | --- | --- |
| **veloxloop** | 53,188 | 46,267 | 17,377 |
| **asyncio** | 48,237 | 42,851 | 13,244 |
| **uvloop** | 50,078 | 44,634 | 16,632 |

### 1KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 53,188.0 | 0.020ms | 0.030ms | 0.010ms | 0.700ms |
| **asyncio** | 48,236.6 | 0.021ms | 0.038ms | 0.020ms | 0.380ms |
| **uvloop** | 50,078.5 | 0.021ms | 0.039ms | 0.020ms | 0.940ms |

### 10KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 46,266.7 | 0.021ms | 0.038ms | 0.020ms | 0.840ms |
| **asyncio** | 42,851.1 | 0.022ms | 0.039ms | 0.020ms | 0.280ms |
| **uvloop** | 44,634.2 | 0.021ms | 0.039ms | 0.020ms | 0.860ms |

### 100KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 17,376.8 | 0.055ms | 0.122ms | 0.040ms | 0.760ms |
| **asyncio** | 13,244.4 | 0.074ms | 0.159ms | 0.050ms | 1.890ms |
| **uvloop** | 16,631.5 | 0.059ms | 0.138ms | 0.040ms | 1.280ms |


## Protocol

TCP echo server with `asyncio.Protocol` comparison.


### Overview (1 concurrent connection)
| Loop | 1KB rps | 10KB rps | 100KB rps |
| --- | --- | --- | --- |
| **veloxloop** | 69,388 | 56,717 | 25,166 |
| **asyncio** | 57,528 | 51,206 | 23,630 |
| **uvloop** | 71,504 | 60,978 | 26,113 |

### 1KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 69,388.2 | 0.012ms | 0.029ms | 0.010ms | 1.950ms |
| **asyncio** | 57,527.8 | 0.017ms | 0.035ms | 0.010ms | 0.890ms |
| **uvloop** | 71,503.9 | 0.011ms | 0.028ms | 0.010ms | 1.080ms |

### 10KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 56,717.1 | 0.017ms | 0.033ms | 0.010ms | 1.630ms |
| **asyncio** | 51,206.1 | 0.020ms | 0.039ms | 0.010ms | 2.330ms |
| **uvloop** | 60,977.9 | 0.016ms | 0.030ms | 0.010ms | 0.670ms |

### 100KB Details

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 25,165.9 | 0.040ms | 0.059ms | 0.030ms | 0.950ms |
| **asyncio** | 23,630.5 | 0.042ms | 0.076ms | 0.030ms | 1.000ms |
| **uvloop** | 26,113.3 | 0.040ms | 0.051ms | 0.030ms | 0.320ms |


## Concurrency Scaling

TCP echo server performance with different concurrency levels (1KB messages).


### Overview

| Loop| 4 conn | 7 conn |
| --- | --- | --- |
| **veloxloop** | 76,879 | 74,948 |
| **asyncio** | 49,563 | 44,452 |
| **uvloop** | 67,675 | 72,204 |

### 4 Concurrent Connections

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 76,879.2 | 0.050ms | 0.104ms | 0.010ms | 3.230ms |
| **asyncio** | 49,563.4 | 0.079ms | 0.123ms | 0.010ms | 1.040ms |
| **uvloop** | 67,675.1 | 0.057ms | 0.088ms | 0.020ms | 1.950ms |

### 7 Concurrent Connections

| Loop | RPS | Mean Latency | 99p Latency | Min | Max |
| --- | --- | --- | --- | --- | --- |
| **veloxloop** | 74,947.7 | 0.093ms | 0.198ms | 0.010ms | 8.780ms |
| **asyncio** | 44,451.8 | 0.155ms | 0.242ms | 0.010ms | 2.620ms |
| **uvloop** | 72,204.3 | 0.095ms | 0.126ms | 0.040ms | 1.100ms |

