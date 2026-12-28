FROM oven/bun:1 AS frontend
WORKDIR /app
COPY frontend/package.json frontend/bun.lock ./
RUN bun install --frozen-lockfile
COPY frontend/ ./
RUN bun run build

FROM rust:1-slim-trixie AS backend
WORKDIR /app
COPY backend/ ./
RUN cargo build --release --locked


FROM debian:trixie-slim
WORKDIR /app
COPY --from=backend /app/target/release/backend /usr/local/bin/system-tracker
COPY --from=frontend /app/dist ./dist
ENV ADDR="0.0.0.0:8080"
ENV STATIC_DIR="/app/dist"
USER nobody
EXPOSE 8080 
CMD ["system-tracker"]