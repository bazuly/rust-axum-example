# Этап 1: Сборка
FROM rust:1.80 as builder
WORKDIR /app
# Копируем Cargo файлы для кэширования зависимостей
COPY Cargo.toml Cargo.lock ./
# Создаем пустой проект для компиляции зависимостей (ускоряет повторную сборку)
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
# Теперь копируем реальный исходный код
COPY . .
# Обновляем метку времени main.rs и собираем проект
RUN touch src/main.rs && cargo build --release

# Этап 2: Финальный образ (Runtime)
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libpq-dev ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
# Копируем только скомпилированный бинарник из первого этапа
COPY --from=builder /app/target/release/rust /app/voxiter-app
# Копируем конфиг (если он у тебя в файле)
COPY --from=builder /app/config.yaml /app/config.yaml

CMD ["./voxiter-app"]
