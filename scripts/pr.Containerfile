# pr.yml's Ubuntu, for a machine whose own system is older.
# ubuntu:24.04 on 2027-01-01; a newer digest comes from Docker Hub.
FROM docker.io/library/ubuntu@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09
RUN apt-get update -q && DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends \
  build-essential ca-certificates curl file gh git git-lfs perl pkg-config procps python3 python3-venv python3-yaml rsync sudo systemd tini unzip xz-utils zip zstd
# Without zstd or systemd, two of pr.yml's scripts skip and pass.
RUN command -v zstd && command -v rsync && command -v tini && test -x /usr/lib/systemd/systemd
ARG uid
RUN useradd -u "$uid" -m runner && echo 'runner ALL=(ALL) NOPASSWD:ALL' >/etc/sudoers.d/runner
USER runner
