# SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
# SPDX-License-Identifier: AGPL-3.0-or-later

FROM rust:1.100.0-slim-trixie@sha256:24516ae4487ab804e3db145c93f7240e58e225587ab9b7c62ea31a218727bf67 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY src ./src
COPY README.md ./
COPY deploy/healthcheck.rs ./deploy/healthcheck.rs
ARG CLINCALC_COMMIT
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    printf '%s' "$CLINCALC_COMMIT" | grep -Eq '^[0-9a-f]{40}$' \
    && cargo +1.100.0 build --locked --release --bin clincalc \
    && cp target/release/clincalc /usr/local/bin/clincalc \
    && rustc +1.100.0 --edition=2024 -O -C strip=symbols deploy/healthcheck.rs -o /usr/local/bin/clincalc-healthcheck

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:29ee70762214fe8190cea04ef1c0a84a8365879e047ce8f911ae5a5ab2355fa2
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
