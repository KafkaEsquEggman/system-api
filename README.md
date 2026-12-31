<h1>
  
<picture>
    
<source media="(prefers-color-scheme: dark)" srcset="docs/logo-dark.svg">
    
<img src="docs/logo-light.svg" alt="Talaia" height="64">
  
</picture>
</h1>

A small dashboard that shows how a Linux machine is doing, live: CPU, memory,
temperature and uptime. The backend is written in Rust and the frontend in
React. Both ship as a single Docker image.

**[Live demo](https://talaia.onrender.com)** (simulated data; the first
load can take about a minute while the server wakes up)

![Talaia dashboard showing CPU, memory, temperature and uptime](docs/screenshot.png)

## Try it

The demo mode serves simulated data, so it runs anywhere:

```sh
docker build -t talaia .
docker run --rm --init -p 8080:8080 -e DEMO=true talaia
```

Then open <http://localhost:8080>.

## Monitor a real machine

You need [Rust](https://www.rust-lang.org/tools/install) 1.95 or newer and
[Bun](https://bun.sh).

```sh
cd frontend
bun install
bun run build

cd ../backend
cargo run --release
```

> [!WARNING]
> There is no authentication yet. By default the server only listens on
> `127.0.0.1`. Do not expose real metrics to the internet.

## Configuration

Each option can be set with a flag or an environment variable.

| Flag           | Variable     | Default            | Description                      |
| -------------- | ------------ | ------------------ | -------------------------------- |
| `--demo`       | `DEMO`       | `false`            | Serve simulated metrics          |
| `--addr`       | `ADDR`       | `127.0.0.1:8080`   | Address and port to listen on    |
| `--static-dir` | `STATIC_DIR` | `../frontend/dist` | Folder with the built frontend   |

The Docker image sets `ADDR` and `STATIC_DIR` for you.

## API

| Endpoint           | Description                                      |
| ------------------ | ------------------------------------------------ |
| `GET /api/health`  | Returns `{"status":"ok"}`                        |
| `GET /api/metrics` | Latest reading, as JSON                          |
| `GET /api/stream`  | One reading per second, as Server-Sent Events    |
| `GET /api/info`    | Tells whether the server runs in demo mode       |

```json
{
  "cpu_percent": 2.1,
  "memory_used_bytes": 7633510400,
  "memory_total_bytes": 16661897216,
  "memory_percent": 45.8,
  "uptime_secs": 36885,
  "temperature_celsius": 67.9,
  "disks": [
    {
      "mount_point": "/",
      "used_bytes": 1090972389376,
      "total_bytes": 1997621166080,
      "used_percent": 54.6
    }
  ],
  "network": {
    "received_bytes_per_sec": 3145728,
    "sent_bytes_per_sec": 524288
  }
}
```

`temperature_celsius` is `null` when the machine exposes no sensor.
`network` is `null` until there are two readings to compare.

## How it works

```
sysinfo or demo data
        |
    Collector          trait, one implementation per source
        |
  MetricsService       one background task, reads once per second
        |
   watch channel
     |       |
 /metrics  /stream     axum
     |       |
  TanStack Query       cache in the browser
        |
    Dashboard
```

The backend is split into layers, and dependencies only point inwards:

| Folder            | Contains                                | Depends on              |
| ----------------- | --------------------------------------- | ----------------------- |
| `domain/`         | Metrics and their rules                 | Nothing                 |
| `application/`    | Use cases and the traits they need      | `domain`                |
| `infrastructure/` | Collectors: real system and demo        | `application`, `domain` |
| `http/`           | Routes, handlers and JSON types         | `application`, `domain` |

The reasons behind these choices, and what they cost, are in
[docs/decisions.md](docs/decisions.md).

## Development

Run both in separate terminals. Vite reloads on every change and forwards
`/api` to the backend.

```sh
# Terminal 1
cd backend
cargo run -- --demo

# Terminal 2
cd frontend
bun install
bun run dev
```

Checks, also run by GitHub Actions on every pull request and every push to
`main`:

```sh
# backend/
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked

# frontend/
bun run lint
bun run test
bun run build
```

## Roadmap

The goal: Talaia should tell you what happened on your server, not just show
numbers.

- [x] Current metrics
- [x] Live updates and CPU chart
- [x] Public demo
- [x] Disk and network usage
- [ ] Service checks (is Jellyfin up?)
- [ ] History: last hour, day and week
- [ ] Incident timeline: what happened, when, and which process caused it
- [ ] Alerts
- [ ] Prebuilt image and authentication

## License

[MIT](LICENSE)