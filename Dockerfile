# SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
# SPDX-License-Identifier: AGPL-3.0-or-later

FROM rust:1.100.1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS build
WORKDIR /src
# Use the pinned builder image's toolchain, not the workspace's rustup override.
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY README.md ./
COPY deploy/healthcheck.rs ./deploy/healthcheck.rs
ARG CLINCALC_COMMIT
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    printf '%s' "$CLINCALC_COMMIT" | grep -Eq '^[0-9a-f]{40}$' \
    && cargo build --locked --release --bin clincalc \
    && cp target/release/clincalc /usr/local/bin/clincalc \
    && rustc --edition=2024 -O -C strip=symbols deploy/healthcheck.rs -o /usr/local/bin/clincalc-healthcheck

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
ARG CLINCALC_COMMIT
LABEL org.opencontainers.image.title="clincalc" \
      org.opencontainers.image.source="https://github.com/ohtf/clincalc" \
      org.opencontainers.image.licenses="AGPL-3.0-or-later AND LGPL-3.0-or-later" \
      org.opencontainers.image.revision="$CLINCALC_COMMIT"
COPY --from=build /usr/local/bin/clincalc /usr/local/bin/clincalc
COPY --from=build /usr/local/bin/clincalc-healthcheck /usr/local/bin/clincalc-healthcheck
COPY LICENSE /usr/share/doc/clincalc/
COPY LICENSES /usr/share/doc/clincalc/LICENSES
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=3s --start-period=5s \
    CMD ["/usr/local/bin/clincalc-healthcheck"]
ENTRYPOINT ["/usr/local/bin/clincalc"]
CMD ["api", "--host", "0.0.0.0"]
