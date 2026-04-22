#!/bin/bash
set -e

echo "=== leanote-rs 开发服务启动 ==="

# Check MongoDB
if ! mongosh --eval "db.runCommand({ping:1})" --quiet > /dev/null 2>&1; then
  echo "⚠ MongoDB 未运行，请先启动 MongoDB"
  exit 1
fi

# Check .env
if [ ! -f .env ] || ! grep -q "JWT_SECRET" .env; then
  echo "⚠ 未找到配置，正在生成 .env ..."
  cp .env.example .env
  SECRET=$(openssl rand -hex 32 2>/dev/null || head -c 32 /dev/urandom | xxd -p)
  sed -i.bak "s/change-me-in-production/$SECRET/" .env
  rm -f .env.bak
  echo "✓ .env 已生成 (JWT_SECRET 已随机化)"
fi

# Install frontend deps if needed
if [ ! -d web/node_modules ]; then
  echo "⚠ 前端依赖未安装，正在安装..."
  (cd web && npm install --cache /tmp/npm-cache)
fi

# Start backend and frontend
echo ""
echo "✓ 启动后端 (http://localhost:9000)"
echo "✓ 启动前端 (http://localhost:3000)"
echo "  按 Ctrl+C 停止"
echo ""

# Trap Ctrl+C to kill both
trap 'kill 0' INT

cargo run -p leanote-api &
(cd web && npx vite --host) &

wait