# tiktok-streak
docker build -t tiktok-streak .
docker rm -f tiktok
docker run -d --name tiktok --init --restart unless-stopped \
  -v "$PWD/src:/src:ro" \
  tiktok-streak
