# leanote-rs 常见问题与排查指南

本文记录了实际开发过程中遇到的所有问题及解决方法。

---

## 1. npm install 报 EACCES 权限错误

**现象：**

```
npm error code EACCES
npm error syscall mkdir
npm error path /Users/jiangyichen/.npm/_cacache/...
npm error errno EACCES
npm error Your cache folder contains root-owned files
```

**原因：** npm 全局缓存目录 `~/.npm/` 中有 root 权限的文件（通常是因为之前用 `sudo npm install` 造成）。

**解决方法：** 指定临时缓存目录绕过：

```bash
npm install --cache /tmp/npm-cache
```

如果想永久修复，可以修复缓存目录权限：

```bash
sudo chown -R $(whoami) ~/.npm
```

---

## 2. brew install 报 lock 文件冲突

**现象：**

```
Error: A `brew install mongodb-community@7.0` process has already locked
...icu4c@78--78.3.arm64_tahoe.bottle.tar.gz.incomplete
```

**原因：** 之前 brew install 被中断（如超时），留下了 `.incomplete` 或 `.lock` 文件。

**解决方法：** 删除残留的锁文件，然后重试：

```bash
# 查找所有 .incomplete 和 .lock 文件
find ~/Library/Caches/Homebrew/downloads -name "*.incomplete" -o -name "*.lock"

# 删除它们
rm -f ~/Library/Caches/Homebrew/downloads/*.incomplete
rm -f ~/Library/Caches/Homebrew/downloads/*.lock

# 重新安装
brew install <formula>
```

---

## 3. 端口 9000 被占用（Address already in use）

**现象：**

```
Error: Os { code: 48, kind: AddrInUse, message: "Address already in use" }
```

**原因：** 之前的后端进程还在后台运行。

**解决方法：**

```bash
# 查找占用端口的进程
lsof -i :9000

# 或直接查找 leanote 进程
ps aux | grep leanote

# 杀掉进程（替换为实际的 PID）
kill <PID>

# 如果 kill 无效，强制杀掉
kill -9 <PID>

# 确认已释放
lsof -i :9000
# 应该没有输出
```

---

## 4. vue-tsc 找不到（sh: vue-tsc: command not found）

**现象：**

```
sh: vue-tsc: command not found
```

**原因：** `npm run build` 的脚本 `vue-tsc -b && vite build` 中，`vue-tsc` 作为本地开发依赖安装在 `node_modules/.bin/`，但如果 `node_modules` 不存在或 PATH 不对就会报错。

**解决方法：**

```bash
# 方法一：先确保依赖已安装
cd web
npm install --cache /tmp/npm-cache

# 方法二：直接用 npx 调用
npx vue-tsc -b && npx vite build

# 方法三：只用 vite build（跳过类型检查）
./node_modules/.bin/vite build
```

> 实际开发中，`vue-tsc` 类型检查可能报一些 tsconfig 配置问题（如 `composite` 和 `ImportMeta`），这些是配置层面的，不影响运行。如果遇到，可以跳过类型检查直接用 `vite build`。

---

## 5. .env 文件内容错误（被 gitignore 内容覆盖）

**现象：** 后端启动时连接 MongoDB 失败或配置读取异常。

**原因：** `.env` 文件被 `.gitignore` 的内容覆盖了，而不是包含实际配置。

**解决方法：** 重新从模板生成：

```bash
cp .env.example .env
# 然后编辑 .env，至少修改 JWT_SECRET
```

**正确的 .env 内容应该是：**

```
SERVER_HOST=0.0.0.0
SERVER_PORT=9000
MONGODB_URL=mongodb://127.0.0.1:27017
MONGODB_DB=leanote_rs
JWT_SECRET=你自己的随机字符串
ACCESS_TOKEN_TTL=900
REFRESH_TOKEN_TTL=604800
CORS_ORIGINS=http://localhost:3000
UPLOAD_DIR=./uploads
MAX_IMAGE_SIZE_MB=10
MAX_ATTACH_SIZE_MB=50
```

生成随机 JWT_SECRET：

```bash
openssl rand -hex 32
```

---

## 6. MongoDB 未安装或未运行

**现象：** 后端启动报 MongoDB 连接错误。

**解决方法（macOS）：**

```bash
# 安装
brew tap mongodb/brew
brew install mongodb-community@7.0

# 启动（开机自启）
brew services start mongodb-community@7.0

# 启动（仅本次，终端关闭即停）
mongod --config /opt/homebrew/etc/mongod.conf

# 验证是否运行
mongosh --eval "db.runCommand({ping:1})"
# 应输出 { ok: 1 }

# 停止
brew services stop mongodb-community@7.0

# 查看状态
brew services list | grep mongodb
```

**常见问题：**

- 如果 `mongosh` 报连接失败，先确认 MongoDB 进程是否在运行：`ps aux | grep mongod`
- 如果端口号不是默认 27017，需要在 `.env` 中的 `MONGODB_URL` 指定
- 如果 MongoDB 日志报 `Data directory /usr/local/var/mongodb not found`，需要手动创建：`sudo mkdir -p /usr/local/var/mongodb`

---

## 7. Vite 前端构建报 Vue 模板错误

**现象：**

```
[vite:vue] Element is missing end tag.
```

**原因：** Vue SFC 的 `<template>` 中 HTML 标签没有正确闭合。常见于编辑时误删了 `</div>` 等闭合标签。

**解决方法：** 对照模板结构，逐层检查标签是否配对。可以用 VS Code 的 HTML 格式化功能自动对齐来发现问题。

**排查技巧：**

```bash
# 构建看具体报错行号
cd web && npx vite build

# 报错示例：
# src/layouts/MainLayout.vue (4:7): Element is missing end tag.
#                                       ^ 行号
# 去该文件检查对应行附近的标签闭合情况
```

---

## 8. curl 测试 API 返回 404

**现象：** 所有 API 端点都返回 404。

**原因：** 可能启动了旧版本的后端进程（代码更新后没有重启）。

**解决方法：**

```bash
# 1. 杀掉旧进程
lsof -i :9000
kill <PID>

# 2. 重新编译并启动
cargo run -p leanote-api

# 3. 验证
curl -s -o /dev/null -w "%{http_code}" http://localhost:9000/api/v1/health
# 应输出 200
```

---

## 9. 注册/登录 API 测试

**注册：**

```bash
curl -s http://localhost:9000/api/v1/auth/register \
  -X POST \
  -H "Content-Type: application/json" \
  -d '{"email":"demo@example.com","username":"demo","password":"demo123456"}'
```

成功返回：`{"ok":true,"id":"...","username":"demo","email":"demo@example.com"}`

如果返回 `{"ok":false,"msg":"Conflict: Email already exists"}`，说明该邮箱已注册，换个邮箱或直接登录。

**登录：**

```bash
curl -s http://localhost:9000/api/v1/auth/login \
  -X POST \
  -H "Content-Type: application/json" \
  -d '{"email":"demo@example.com","password":"demo123456"}'
```

成功返回：`{"access_token":"eyJ...","refresh_token":"eyJ...","expires_in":900}`

如果返回 `{"ok":false,"msg":"Unauthorized: Invalid credentials"}`，说明密码错误或账号不存在。

**用 token 访问受保护接口：**

```bash
# 获取 token
TOKEN=$(curl -s http://localhost:9000/api/v1/auth/login \
  -X POST \
  -H "Content-Type: application/json" \
  -d '{"email":"demo@example.com","password":"demo123456"}' \
  | python3 -c "import sys,json; print(json.load(sys.stdin)['access_token'])")

# 列出笔记本
curl -s http://localhost:9000/api/v1/notebooks \
  -H "Authorization: Bearer $TOKEN" | python3 -m json.tool
```

---

## 10. 设置管理员角色

新注册用户默认角色是 `normal`，无法访问 `/admin` 页面。需要手动在 MongoDB 中修改：

```bash
mongosh leanote_rs

# 查找用户
db.users.find({}, {email: 1, role: 1})

# 设为管理员
db.users.updateOne(
  { email: "demo@example.com" },
  { $set: { role: "admin" } }
)

# 验证
db.users.findOne({ email: "demo@example.com" }, { email: 1, role: 1 })

# 退出
exit
```

> 修改后需要重新登录，前端会从 `/users/me` 获取最新角色。

---

## 11. npm 缓存权限问题永久修复

如果经常遇到 npm 缓存权限错误：

```bash
# 查看当前缓存目录
npm config get cache

# 修复权限
sudo chown -R $(whoami) ~/.npm

# 或者指定全局缓存目录
npm config set cache /tmp/npm-cache --global
```

---

## 12. 快速排查清单

遇到问题时，按顺序检查：

```bash
# 1. MongoDB 是否在运行？
mongosh --eval "db.runCommand({ping:1})" --quiet
# 应输出 { ok: 1 }

# 2. 后端是否在运行？
lsof -i :9000
# 应有输出

# 3. 前端是否在运行？
lsof -i :3000
# 应有输出

# 4. 后端 API 是否正常？
curl -s -o /dev/null -w "%{http_code}" http://localhost:9000/api/v1/health
# 应输出 200

# 5. 前端代理是否正常？
curl -s -o /dev/null -w "%{http_code}" http://localhost:3000/api/v1/health
# 应输出 200

# 6. .env 配置是否存在？
cat .env | head -3
# 应显示 SERVER_HOST=0.0.0.0 等

# 7. 前端依赖是否已安装？
ls web/node_modules/.bin/vite
# 应有输出
```