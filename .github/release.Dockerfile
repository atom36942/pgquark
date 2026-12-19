# The release image: the release's own Linux binaries, one per architecture (the release job puts them in dist/linux/<arch>/).
FROM alpine:3
ARG TARGETARCH
COPY dist/linux/${TARGETARCH}/pgquark /usr/local/bin/pgquark
USER 65532:65532
ENV XDG_CONFIG_HOME=/tmp
EXPOSE 5480
ENTRYPOINT ["pgquark", "--bind", "0.0.0.0", "--port", "5480", "--no-open"]
