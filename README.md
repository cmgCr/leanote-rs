# leanote-rs

Leanote 的 Rust 重写版本，使用 Axum + MongoDB + 前后端分离架构。

## 技术栈

| 层 | 技术 |
|---|------|
| Web 框架 | Axum 0.8 |
| 异步运行时 | Tokio |
| 数据库 | MongoDB (官方 driver v3) |
| 序列化 | serde + serde_json + bson |
| 认证 | JWT (jsonwebtoken) |
| 密码哈希 | argon2 |
| 错误处理 | thiserror |
| 日志 | tracing + tracing-subscriber |

## 项目结构

```
leanote-rs/
├── Cargo.toml                  # Workspace 根
├── crates/
│   ├── leanote-core/            # 域模型、DTO、错误类型
│   │   └── src/
│   │       ├── model/           # User, Note, Notebook, Tag, Share, Blog...
│   │       ├── dto/             # 请求/响应 DTO
│   │       └── error.rs         # 统一错误类型 AppError
│   ├── leanote-db/              # 数据库访问层
│   │   └── src/
│   │       ├── pool.rs          # MongoDB 连接池
│   │       ├── migration.rs     # 数据库迁移 & 索引
│   │       └── repo/            # Repository trait + MongoDB 实现
│   │           ├── user.rs / mongo_user.rs
│   │           ├── notebook.rs / mongo_notebook.rs
│   │           ├── note.rs / mongo_note.rs
│   │           ├── note_content.rs / mongo_note_content.rs
│   │           ├── note_content_history.rs / mongo_note_content_history.rs
│   │           ├── tag.rs / mongo_tag.rs
│   │           ├── file.rs / mongo_file.rs
│   │           ├── attach.rs / mongo_attach.rs
│   │           ├── blog_comment.rs / mongo_blog_comment.rs
│   │           ├── blog_like.rs / mongo_blog_like.rs
│   │           ├── share_note.rs / mongo_share_note.rs
│   │           ├── share_notebook.rs / mongo_share_notebook.rs
│   │           └── user_blog.rs / mongo_user_blog.rs
│   ├── leanote-service/         # 业务逻辑层
│   │   └── src/
│   │       ├── auth.rs          # JWT 认证 & 密码验证
│   │       ├── user.rs          # 用户服务
│   │       ├── notebook.rs      # 笔记本服务
│   │       ├── note.rs          # 笔记服务
│   │       ├── tag.rs           # 标签服务
│   │       ├── file.rs          # 文件/图片上传服务
│   │       ├── attach.rs        # 附件管理服务
│   │       ├── blog.rs          # 博客服务
│   │       ├── share.rs         # 分享服务 (笔记+笔记本)
│   │       ├── sync.rs          # USN 增量同步服务
│   │       └── blog_settings.rs # 博客设置服务
│   └── leanote-api/             # HTTP API 层 (Axum)
│       └── src/
│           ├── main.rs          # 入口
│           ├── config.rs        # 配置加载
│           ├── state.rs         # AppState 依赖注入
│           ├── router.rs        # 路由注册
│           ├── error.rs         # ApiError → IntoResponse
│           ├── handler/         # HTTP handlers
│           ├── middleware/auth.rs # JWT 认证中间件
│           └── extractor/auth_user.rs # 认证用户提取器
├── .env.example                 # 环境变量模板
└── README.md
```

## 开发路线图

### P0 — 基础设施 ✅

- [x] 项目脚手架 & Cargo workspace
- [x] core/db/service/api 四层架构
- [x] 统一错误类型 & IntoResponse
- [x] MongoDB 连接池 & 迁移 & 索引
- [x] JWT 认证中间件 (access_token + refresh_token)
- [x] RESTful 路由 & CORS

### P1 — 核心功能 ✅

- [x] 用户注册/登录 (argon2 密码哈希 + MD5 旧密码兼容自动升级)
- [x] Token 刷新 & 登出
- [x] 用户信息 CRUD
- [x] 笔记本 CRUD (树形结构，软删除)
- [x] 笔记 CRUD + 内容读写 (软删除，所有权校验)
- [x] 标签 CRUD (自动计数)

### P2 — 内容与附件 ✅

- [x] 图片上传/浏览/删除 (带文件类型和大小校验)
- [x] 附件上传/下载/删除 (关联笔记)
- [x] 笔记内容历史版本 (最多保留10个版本)

### P3 — 社交/博客功能 ✅

- [x] 博客发布/取消 (is_blog 标记，公开页面 API)
- [x] 博客点赞 (toggle like)
- [x] 博客评论 (增删，分页)
- [x] 阅读计数 (read_num 自增)
- [x] 笔记分享 (按邮件分享，权限控制)
- [x] 笔记本分享 (按邮件分享，权限管理)
- [x] 复制共享笔记 (验证权限后复制到自己的笔记本)
- [x] 博客设置 (标题/副标题/Logo/评论开关/排序)
- [x] 头像上传 (复用文件服务，存储路径到用户记录)
- [x] 创建笔记时自动设置 public_time

### P4 — USN 同步 ✅

- [x] USN (Update Sequence Number) 增量同步 API
- [x] 用户 last_usn 原子自增
- [x] Notebook/Note/Tag 按 usn 增量拉取
- [x] 笔记本/笔记更新时的冲突检测 (usn 版本号)
- [x] 复合索引 (user_id + usn)

### P5 — 管理与运维 ✅

- [x] 管理后台 API (用户列表/详情/封禁/激活/角色管理)
- [x] 数据迁移脚本 (从旧 leanote MongoDB 导入)
- [x] 健康检查 & Prometheus 指标端点

### P6 — 前端 ✅

- [x] SPA 项目脚手架 (Vue 3 + Vite + TypeScript + Pinia + Element Plus)
- [x] 登录/注册页面 + JWT 自动刷新
- [x] 主布局 (侧边栏笔记本树 + 笔记列表 + Tiptap 编辑器)
- [x] 笔记本树右键菜单 (新建子笔记本、重命名、删除)
- [x] 笔记编辑器 (标签增删、博客发布开关、删除按钮、富文本工具栏)
- [x] 博客列表页 + 博客文章详情页 + 博客设置对话框 + 评论 + 点赞
- [x] 分享页面 (分享笔记/笔记本、查看分享给我、我的分享记录、复制共享笔记)
- [x] 管理后台页面 (用户列表、搜索、编辑角色/状态、删除)

## 快速开始

### 前置条件

- Rust 1.75+ (`rustup`)
- MongoDB 7.0+

### 运行开发服务器

```bash
cp .env.example .env
# 编辑 .env 配置 MongoDB 连接和 JWT 密钥
cargo run -p leanote-api
```

服务默认监听 `http://0.0.0.0:9000`，首次启动自动运行数据库迁移和索引创建。

### 从旧 leanote 迁移数据

```bash
# 默认：从本地 leanote 库迁移到 leanote_rs 库
cargo run -p leanote-migrate

# 自定义源和目标
cargo run -p leanote-migrate \
  --source-url mongodb://127.0.0.1:27017 \
  --source-db leanote \
  --target-url mongodb://127.0.0.1:27017 \
  --target-db leanote_rs

# 跳过特定集合
cargo run -p leanote-migrate --skip-users --skip-notes
```

迁移内容包括：用户(保留旧MD5密码自动升级)、笔记本、笔记+内容、标签、博客设置、评论、点赞、分享记录。

### 环境变量

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `SERVER_HOST` | `0.0.0.0` | 监听地址 |
| `SERVER_PORT` | `9000` | 监听端口 |
| `CORS_ORIGINS` | `http://localhost:3000` | 允许的 CORS 来源 (逗号分隔) |
| `MONGODB_URL` | `mongodb://127.0.0.1:27017` | MongoDB 连接地址 |
| `MONGODB_DB` | `leanote_rs` | 数据库名称 |
| `DB_POOL_SIZE` | `50` | 连接池大小 |
| `JWT_SECRET` | `change-me-in-production` | JWT 签名密钥 (生产环境务必修改) |
| `ACCESS_TOKEN_TTL` | `900` | Access Token 有效期 (秒) |
| `REFRESH_TOKEN_TTL` | `604800` | Refresh Token 有效期 (秒) |
| `UPLOAD_DIR` | `./uploads` | 上传文件目录 |
| `MAX_IMAGE_SIZE_MB` | `10` | 图片上传大小限制 (MB) |
| `MAX_ATTACH_SIZE_MB` | `50` | 附件上传大小限制 (MB) |

## API 文档

所有 API 路由前缀为 `/api/v1`。受保护接口需在请求头携带 `Authorization: Bearer <token>`。

### 错误响应

```json
{ "ok": false, "msg": "错误描述" }
```

HTTP 状态码：`400`(参数错误)、`401`(未认证)、`403`(无权限)、`404`(未找到)、`409`(冲突)、`413`(文件过大)、`415`(不支持的类型)、`500`(服务错误)。

---

### 认证

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/auth/register` | 注册新用户 |
| POST | `/auth/login` | 登录，返回 access_token + refresh_token |
| POST | `/auth/refresh` | 刷新 token |
| POST | `/auth/logout` | 登出 |

#### 注册

```bash
curl -X POST http://localhost:9000/api/v1/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"user@example.com","username":"demo","password":"mypass123"}'
```

#### 登录

```bash
curl -X POST http://localhost:9000/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"user@example.com","password":"mypass123"}'
```

返回 `access_token` 和 `refresh_token`。

#### 刷新 Token

```bash
curl -X POST http://localhost:9000/api/v1/auth/refresh \
  -H "Content-Type: application/json" \
  -d '{"refresh_token":"..."}'
```

---

### 用户

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/users/me` | 获取当前用户信息 |
| PUT | `/users/me` | 更新用户信息 |
| POST | `/users/avatar` | 上传头像 |

所有接口需认证。上传头像为 multipart/form-data，字段名 `file`。

---

### 笔记本

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/notebooks` | 列出当前用户所有笔记本 |
| POST | `/notebooks` | 创建笔记本 |
| PUT | `/notebooks/{id}` | 更新笔记本 |
| DELETE | `/notebooks/{id}` | 删除笔记本 (软删除) |

创建笔记本示例：

```bash
curl -X POST http://localhost:9000/api/v1/notebooks \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title":"我的笔记本","parent_id":null}'
```

---

### 笔记

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/notes` | 列出笔记 (支持 ?notebook_id=&page=&limit=) |
| GET | `/notes/{id}` | 获取单个笔记 |
| POST | `/notes` | 创建笔记 |
| PUT | `/notes/{id}` | 更新笔记 |
| DELETE | `/notes/{id}` | 删除笔记 (软删除) |
| GET | `/notes/{id}/history` | 获取笔记内容历史版本 |

创建笔记示例：

```bash
curl -X POST http://localhost:9000/api/v1/notes \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"notebook_id":"...","title":"Rust笔记","content":"# Hello","tags":["rust"]}'
```

`is_blog` 设为 `true` 时自动设置 `public_time`。更新时若传 `usn` 字段，与服务器版本不匹配则返回 `409 Conflict`。

---

### 标签

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/tags` | 列出标签 (按使用次数降序) |
| POST | `/tags` | 创建标签 |
| DELETE | `/tags/{id}` | 删除标签 |

---

### 文件/图片

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/files/images` | 上传图片 (multipart) |
| GET | `/files/images/{id}` | 获取图片 |
| GET | `/files/images?page=&limit=` | 列出图片 |
| DELETE | `/files/images/{id}` | 删除图片 |

---

### 附件

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/files/attachs` | 上传附件 (multipart: file + note_id) |
| GET | `/files/attachs/{note_id}` | 列出笔记的附件 |
| GET | `/files/attachs/download/{id}` | 下载附件 |
| DELETE | `/files/attachs/{id}` | 删除附件 |

---

### 博客

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/blog/posts/{user_id}` | 列出用户的博客文章 (公开) |
| GET | `/blog/posts/{id}/detail` | 获取博客文章详情 (公开) |
| POST | `/blog/posts/{id}/like` | 点赞/取消点赞 |
| POST | `/blog/posts/{id}/comments` | 添加评论 |
| DELETE | `/blog/posts/{id}/comments/{comment_id}` | 删除评论 |
| GET | `/blog/posts/{id}/comments` | 列出评论 (分页) |

---

### 分享

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/share/notes` | 分享笔记给其他用户 |
| GET | `/share/notes` | 列出分享给我的笔记 |
| GET | `/share/notes/{id}` | 获取分享的笔记内容 |
| DELETE | `/share/notes/{id}` | 取消分享 (分享者或接收者) |
| POST | `/share/notebooks` | 分享笔记本给其他用户 |
| GET | `/share/notebooks` | 列出分享给我的笔记本 |
| GET | `/share/notebooks/{notebook_id}/users` | 列出笔记本的分享用户 |
| PUT | `/share/notebooks/{share_id}/perm` | 更新分享权限 |
| DELETE | `/share/notebooks/{share_id}` | 取消笔记本分享 |
| POST | `/share/notes/copy` | 复制共享笔记到自己的笔记本 |

分享笔记示例：

```bash
curl -X POST http://localhost:9000/api/v1/share/notes \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"note_id":"...","to_email":"other@example.com","perm":0}'
```

`perm`: `0` = 只读, `1` = 可编辑

复制共享笔记：

```bash
curl -X POST http://localhost:9000/api/v1/share/notes/copy \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"note_id":"...","notebook_id":"...","from_user_id":"..."}'
```

---

### 博客设置

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/blog/settings` | 获取博客设置 |
| PUT | `/blog/settings` | 更新博客设置 |

博客设置字段：`title`(标题)、`subtitle`(副标题)、`logo`(Logo URL)、`can_comment`(允许评论)、`per_page_size`(每页文章数)、`sort_field`(排序字段)、`is_asc`(是否升序)

---

### 同步 (USN)

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/sync?after_usn=0&limit=100` | 增量同步 |
| GET | `/sync/usn` | 获取当前 USN |

---

### 管理后台

管理后台需 admin 角色才能访问（注册后需手动在 MongoDB 中将用户 `role` 改为 `"admin"`）。

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/admin/users?page=&limit=` | 列出用户 (分页) |
| GET | `/admin/users/{id}` | 获取用户详情 |
| PUT | `/admin/users/{id}` | 更新用户 (role/status) |
| DELETE | `/admin/users/{id}` | 删除用户 |

更新用户示例（封禁用户）：

```bash
curl -X PUT http://localhost:9000/api/v1/admin/users/{id} \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"status":"banned"}'
```

`status` 可选值：`active`, `banned`；`role` 可选值：`normal`, `admin`

同步响应包含 `usn`(当前最新USN)、`notebooks`、`notes`、`tags` 各数组，每个条目含 `is_deleted` 标记。

---

## 架构设计

### 分层职责

| 层 | Crate | 职责 | 依赖 |
|----|--------|------|------|
| 模型 | leanote-core | 数据模型、DTO、错误定义 | 无外部 crate |
| 数据 | leanote-db | MongoDB CRUD、Repository trait + 实现 | leanote-core, mongodb |
| 服务 | leanote-service | 业务逻辑、事务编排 | leanote-core, leanote-db |
| 接口 | leanote-api | HTTP 路由、Handler、中间件 | 所有 crate + axum |

### 关键设计

- **Repository Pattern**: Service 依赖 trait 而非具体实现，方便测试和替换
- **JWT 双 Token**: access_token (短期) + refresh_token (长期)
- **密码兼容**: 新用户用 argon2，旧 leanote 用户 MD5+salt 自动升级
- **软删除**: Notebook/Note 删除操作设置 `is_deleted: true`
- **USN 同步**: 用户级 `last_usn` 原子自增，实体级 `usn` 字段追踪变更，支持增量同步和冲突检测
- **所有权校验**: 所有写操作验证资源归属

## 许可证

GPL-2.0，与原 leanote 项目一致。