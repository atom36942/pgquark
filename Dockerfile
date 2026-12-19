# pgquark in a container, built from this source:
#   docker build -t pgquark .
#   docker run --rm -p 127.0.0.1:5480:5480 pgquark postgresql://user:password@host.docker.internal:5432/shop
# then open the address it prints. The release image is ghcr.io/atom36942/pgquark (same entrypoint).
FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY . .
RUN cargo build --release --locked && cp target/release/pgquark /pgquark

FROM alpine:3
COPY --from=build /pgquark /usr/local/bin/pgquark
USER 65532:65532
# saved connections and history: /tmp/pgquark/pgquark.json; to keep them, run with --user "$(id -u)" -v ~/.config/pgquark:/tmp/pgquark
ENV XDG_CONFIG_HOME=/tmp
EXPOSE 5480
ENTRYPOINT ["pgquark", "--bind", "0.0.0.0", "--port", "5480", "--no-open"]
