# leanote-rs 使用指南

## 第一次使用

### 第 1 步：安装 MongoDB

本项目依赖 MongoDB 数据库。如果你的电脑上没有安装，按以下步骤操作：

**macOS (Homebrew)：**

```bash
# 添加 MongoDB 的 Homebrew tap
brew tap mongodb/brew

# 安装 MongoDB 7.0
brew install mongodb-community@7.0

# 启动 MongoDB 服务（设为开机自启）
brew services start mongodb-community@7.0

# 验证是否启动成功
mongosh --eval "db.runCommand({ping:1})"
```

如果看到 `{ ok: 1 }` 就说明 MongoDB 已经在运行了。

> 如果不想设为开机自启，可以用 `mongod --config /opt/homebrew/etc/mongod.conf` 手动启动（终端关闭即停止）。

**Linux (Ubuntu/Debian)：**

```bash
# 导入 MongoDB GPG 密钥
curl -fsSL https://www.mongodb.org/static/pgp/server-7.0.asc | \
  sudo gpg -o /usr/share/keyrings/mongodb-server-7.0.gpg --dearmor

# 添加软件源
echo "deb [ signed-by=/usr/share/keyrings/mongodb-server-7.0.gpg ] http://repo.mongodb.org/apt/debian bookworm/mongodb-org/7.0 main" | \
  sudo tee /etc/apt/sources.list.d/mongodb-org-7.0.list

# 安装
sudo apt update
sudo apt install -y mongodb-org

# 启动并设为开机自启
sudo systemctl start mongod
sudo systemctl enable mongod

# 验证
mongosh --eval "db.runCommand({ping:1})"
```

### 第 2 步：安装 Rust

如果还没有安装 Rust：

```bash
# 安装 rustup（Rust 版本管理器）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 按提示选择默认安装即可，安装完成后重新加载环境变量
source "$HOME/.cargo/env"

# 验证
cargo --version
# 应输出类似 cargo 1.xx.x
```

### 第 3 步：安装 Node.js

前端需要 Node.js 18+：

**macOS (Homebrew)：**
```bash
brew install node
```

**Linux：**
```bash
# 使用 NodeSource 安装 Node.js 22
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -
sudo apt install -y nodejs
```

验证：
```bash
node --version   # 应输出 v18+ 或更高
npm --version    # 应输出 9+ 或更高
```

### 第 4 步：配置后端

```bash
# 进入项目目录
cd /Users/jiangyichen/Documents/Code/testGitProject/leanote-rs

# 复制配置文件模板
cp .env.example .env
```

然后编辑 `.env` 文件，至少修改 `JWT_SECRET`（这是 JWT 签名密钥，不要用默认值）：

```bash
# 生成一个随机密钥（macOS/Linux）
openssl rand -hex 32
```

把输出的字符串填入 `.env` 中的 `JWT_SECRET=` 后面。其他配置项可以使用默认值。

`.env` 文件完整内容示例：

```
SERVER_HOST=0.0.0.0
SERVER_PORT=9000
MONGODB_URL=mongodb://127.0.0.1:27017
MONGODB_DB=leanote_rs
JWT_SECRET=你生成的随机字符串
ACCESS_TOKEN_TTL=900
REFRESH_TOKEN_TTL=604800
CORS_ORIGINS=http://localhost:3000
UPLOAD_DIR=./uploads
MAX_IMAGE_SIZE_MB=10
MAX_ATTACH_SIZE_MB=50
```

### 第 5 步：安装前端依赖

```bash
cd web
npm install --cache /tmp/npm-cache
cd ..
```

> 如果 `npm install` 报 `EACCES` 权限错误，加 `--cache /tmp/npm-cache` 参数即可绕过。这个错误是 npm 缓存目录权限问题，不影响功能。

### 第 6 步：启动项目

**方式一：一键脚本（推荐）**

```bash
./start.sh
```

脚本会自动检测 MongoDB 是否运行、检查 `.env` 是否存在（不存在则自动生成随机 JWT_SECRET 并创建）、检查前端依赖是否已安装。然后同时启动后端和前端。

启动后，浏览器打开 **http://localhost:3000** 即可使用。

按 `Ctrl+C` 会同时停止后端和前端。

**方式二：手动启动（需要开两个终端）**

终端 1 — 启动后端：
```bash
cd /Users/jiangyichen/Documents/Code/testGitProject/leanote-rs
cargo run -p leanote-api
```

终端 2 — 启动前端：
```bash
cd /Users/jiangyichen/Documents/Code/testGitProject/leanote-rs/web
npm run dev
```

后端默认监听 **http://localhost:9000**，前端开发服务器默认监听 **http://localhost:3000**，前端会自动把 `/api/v1` 开头的请求代理到后端。

### 第 7 步：注册账号

1. 打开 **http://localhost:3000/register**
2. 填写邮箱、用户名、密码，点注册
3. 自动跳转到登录页，输入刚注册的邮箱和密码登录
4. 进入主界面，左侧是笔记本树，右侧是笔记编辑器

### 第 8 步：设置管理员（可选）

新注册用户默认角色是 `normal`，无法访问管理后台页面。如需管理功能，在 MongoDB 中手动提升权限：

```bash
# 连接到 MongoDB
mongosh leanote_rs

# 把指定邮箱的用户设为管理员
db.users.updateOne(
  { email: "你的邮箱@example.com" },
  { $set: { role: "admin" } }
)

# 退出
exit
```

设为 admin 后，重新登录，侧边栏顶部会出现「管理」按钮。

---

## 每次使用

### 确保 MongoDB 正在运行

**如果之前用 `brew services start` 设为开机自启，MongoDB 会在后台一直运行，可以跳过这一步。**

**如果没有自启，需要手动启动：**

```bash
# macOS 用 brew services
brew services start mongodb-community@7.0

# Linux 用 systemd
sudo systemctl start mongod

# 或者直接前台运行（终端关闭即停止）
mongod --config /opt/homebrew/etc/mongod.conf   # macOS
sudo mongod --config /etc/mongod.conf            # Linux
```

验证 MongoDB 是否在运行：
```bash
mongosh --eval "db.runCommand({ping:1})"
# 应输出 { ok: 1 }
```

### 启动项目

**一键启动：**
```bash
./start.sh
```

**手动启动：**

终端 1：
```bash
cargo run -p leanote-api
```

终端 2：
```bash
cd web && npm run dev
```

浏览器打开 **http://localhost:3000** 即可。

---

## 从旧 leanote 迁移数据（只需一次）

如果你之前在用原版 leanote（Go 版），可以把数据迁移过来：

```bash
# 默认从本地 leanote 库迁移到 leanote_rs 库
cargo run -p leanote-migrate

# 自定义源和目标数据库
cargo run -p leanote-migrate \
  --source-url mongodb://127.0.0.1:27017 \
  --source-db leanote \
  --target-url mongodb://127.0.0.1:27017 \
  --target-db leanote_rs

# 跳过特定集合
cargo run -p leanote-migrate --skip-users --skip-notes
```

迁移内容包括：
- 用户（保留旧 MD5 密码，登录时自动升级为 argon2）
- 笔记本、笔记+内容、标签
- 博客设置、评论、点赞
- 分享记录

> 迁移完成后，旧用户用原密码登录即可，系统会自动将密码从 MD5 升级为 argon2。

---

## 构建前端生产版本

开发时用的是 Vite 开发服务器（`npm run dev`），部署前需要构建：

```bash
cd web
npm run build
```

产出在 `web/dist/` 目录，包含 `index.html` 和所有静态资源文件。可以用 Nginx 托管：

```nginx
server {
    listen 80;
    server_name your-domain.com;
    root /path/to/leanote-rs/web/dist;
    index index.html;

    # 前端路由 history 模式，所有非文件请求回退到 index.html
    location / {
        try_files $uri $uri/ /index.html;
    }

    # API 请求代理到后端
    location /api/ {
        proxy_pass http://127.0.0.1:9000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
    }
}
```

后端仍需单独运行（`cargo run -p leanote-api` 或编译后 `./target/release/leanote-api`）。

生产构建后端：
```bash
cargo build --release -p leanote-api
# 二进制文件在 target/release/leanote-api
```

---

## 功能说明

### 页面功能

| 页面 | 路径 | 说明 |
|------|------|------|
| 登录 | `/login` | 邮箱+密码登录 |
| 注册 | `/register` | 创建新账号 |
| 主界面 | `/` | 笔记本树 + 笔记列表 + 编辑器 |
| 博客 | `/blog` | 查看自己的博客文章列表 |
| 分享 | `/share` | 分享笔记/笔记本、查看分享给我的、管理我的分享 |
| 管理后台 | `/admin` | 用户管理（仅 admin 角色可见） |

### 主界面操作

- **左侧笔记本树**：左键点击切换笔记本，右键（或点击 `⋯`）弹出菜单：新建子笔记本、重命名、删除
- **右上角 `+` 按钮**：新建笔记本或笔记
- **右上角图标按钮**：博客、分享、管理（admin 专用）
- **底部用户名**：点击下拉菜单 → 退出登录

### 笔记编辑器

- 工具栏：加粗、斜体、标题2、有序列表、无序列表、引用、代码块
- 标签：在标签区域输入后回车添加，点击标签上的 `×` 删除
- 博客发布：打开「博客发布」开关即可将笔记发布为博客文章
- 删除笔记：点击红色删除按钮

### 分享功能

- 分享笔记：输入笔记 ID、对方邮箱、选择权限（只读/可编辑）
- 分享笔记本：同上，但分享的是整个笔记本
- 查看分享给我的：切换到「分享给我的笔记/笔记本」标签页
- 复制共享笔记：在分享给我的笔记中点击「复制到我的笔记本」
- 管理我的分享：切换到「我的分享」标签页，可撤销分享、修改权限

### 管理后台

- 用户列表：分页浏览，搜索用户名/邮箱
- 编辑用户：修改角色（admin/normal）、状态（active/disabled）
- 删除用户：点击删除按钮，确认后删除