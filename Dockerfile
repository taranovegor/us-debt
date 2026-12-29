FROM --platform=$BUILDPLATFORM tonistiigi/xx:1.10.0 AS xx

FROM --platform=$BUILDPLATFORM rust:1-alpine AS build
COPY --from=xx / /
RUN apk add --no-cache clang lld
ARG TARGETPLATFORM
RUN xx-apk add --no-cache gcc musl-dev
WORKDIR /app
COPY . .
RUN xx-cargo build --release --locked \
    && xx-verify --static "target/$(xx-cargo --print-target-triple)/release/us-debt" \
    && cp "target/$(xx-cargo --print-target-triple)/release/us-debt" /us-debt

FROM alpine:3
COPY --from=build /us-debt /usr/local/bin/us-debt
CMD ["us-debt", "schedule"]
