# Образ табло. Собирается из корня workspace:
#   docker build -f showboard/Dockerfile -t showboard .
# Корень нужен, потому что Cargo.lock и манифест workspace лежат там.

# Сборка. В Alpine Rust по умолчанию собирает под musl: бинарник статический,
# ему не нужна libc в образе. Версия Rust здесь та же, что в rust-toolchain.toml.
FROM rust:1.100-alpine AS build
WORKDIR /src
COPY . .
# Кеш реестра и target живёт между сборками, но не попадает в слои образа.
# Поэтому бинарник копируем из target в том же RUN.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p showboard \
    && cp target/release/showboard /showboard

# Запуск: пустой образ, только бинарник и афиша. Ни оболочки, ни пакетного менеджера.
FROM scratch
COPY --from=build /showboard /showboard
COPY showboard/data/films.json /data/films.json
# 127.0.0.1 внутри контейнера недоступен снаружи, поэтому слушаем все адреса.
ENV SHOWBOARD_ADDR=0.0.0.0:8080 SHOWBOARD_FILMS=/data/films.json
# В scratch нет /etc/passwd, поэтому пользователь задан числом.
USER 10001:10001
EXPOSE 8080
ENTRYPOINT ["/showboard"]
