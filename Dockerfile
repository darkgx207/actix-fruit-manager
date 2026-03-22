FROM rust:slim

ENV RUST_LOG=info

ARG APP_NAME=fruit-manager
ARG APP_BIN=./target/release/${APP_NAME}

WORKDIR /app

COPY . .

RUN cargo install sqlx-cli
RUN sqlx database create
RUN sqlx migrate run

RUN cargo build --release
RUN mv ${APP_BIN} ./${APP_NAME}
RUN cargo clean

EXPOSE 3000

CMD ["./${APP_NAME}"]
