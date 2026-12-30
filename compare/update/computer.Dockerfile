# A computer that somebody has printshop on: Linux with a Docker of its own, so nothing here touches the one it runs in
FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
  bash ca-certificates curl docker-buildx docker-cli docker-compose docker.io git iproute2 iptables procps python3 sudo \
 && rm -rf /var/lib/apt/lists/* && useradd -m -G docker -s /bin/bash pat && git config --system safe.directory '*'
COPY household.py computer.sh /
CMD ["/computer.sh"]
