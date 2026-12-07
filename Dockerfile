# Rust와 Python을 설치하지 않고 데모를 돌려 보는 이미지.
#   docker build -t rust-claims-demo .
#   docker run -it --rm rust-claims-demo            # 대시보드 (Rust 판)
#   docker run -it --rm rust-claims-demo python     # 대시보드 (Python 판)
#   docker run --rm rust-claims-demo bench          # 화면 없이 두 구현의 결과와 측정값
# 발표 화면(tmux + bacon + hyperfine)은 넣지 않았다. 로컬에 설치해서 쓴다(README "발표하기").

# 1단계: Rust 빌드와 테스트
FROM rust:1.96.1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cd rust && cargo build --release --locked && cargo test --release --locked

# 2단계: 실행. Python 3(표준 라이브러리만) + Rust 실행 파일 + 저장소 파일
# (Python 판 튜토리얼이 rust/src와 concepts/를 실행 중에 읽으므로 저장소를 통째로 넣는다. 수 MB)
FROM python:3.14.6-slim-bookworm
ENV LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TERM=xterm-256color \
    PYTHONDONTWRITEBYTECODE=1
RUN useradd --create-home demo
WORKDIR /app
COPY --chown=demo:demo . .
COPY --from=build --chown=demo:demo /src/rust/target/release/claims rust/target/release/claims
USER demo
# 데이터(시드 42, 100만 건, 약 45MB)는 이미지를 만들 때 한 번 만들어 둔다.
# --rm으로 실행할 때마다 다시 만들지 않아도 되게 하려는 것이다.
RUN python3 -I data/gen.py
ENTRYPOINT ["sh", "docker/entrypoint.sh"]
CMD ["rust"]
