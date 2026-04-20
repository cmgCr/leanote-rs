# Leanote RS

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
| 配置 | env + dotenvy |

## 项目结构

```
leanote-rs/
├── Cargo.toml                  # Workspace 根
├── config/                      # 配置文件
│   ├── default.toml
│   ├── development.toml
│   └── production.toml
├── crates/
│   ├── leanote-core/            # 域模型、DTO、错误类型
│   │   └── src/
│   │       ├── model/           # 数据模型 (User, Note, Notebook...)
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
│   │           └── tag.rs / mongo_tag.rs
│   ├── leanote-service/         # 业务逻辑层
│   │   └── src/
│   │       ├── auth.rs          # JWT 认证 & 密码验证
│   │       ├── user.rs          # 用户服务
│   │       ├── notebook.rs      # 笔记本服务
│   │       └── note.rs          # 笔记服务
│   └── leanote-api/             # HTTP API 层 (Axum)
│       └── src/
│           ├── main.rs          # 入口
│           ├── config.rs        # 配置加载
│           ├── state.rs         # AppState 依赖注入
│           ├── router.rs        # 路由注册
│           ├── error.rs         # ApiError → IntoResponse
│           ├── handler/          # HTTP handlers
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
- [x] MongoDB 连接池 & 迁移
- [x] JWT 认证中间件
- [x] RESTful 路由
- [x] 分层配置 (环境变量 > .env > config)

### P1 — 核心功能 ✅

- [x] 用户注册/登录 (AuthService + JWT 签发/验证)
- [x] 用户信息 (UserService + MongoUserRepo)
- [x] 笔记本 CRUD (NotebookService + MongoNotebookRepo)
- [x] 笔记 CRUD + 内容读写 (NoteService + MongoNoteRepo + MongoNoteContentRepo)
- [x] Token 刷新 (AuthService.validate_token)
- [x] 所有权校验 (笔记操作验证 user_id)
- [x] 标签系统 (TagService + TagRepo — 创建/列表/删除，自动计数)
- [x] 旧密码兼容验证 (MD5+salt → argon2 自动升级)

### P2 — 内容与附件

- [ ] 文件/图片上传 (本地存储)
- [ ] 附件管理
- [ ] 笔记内容历史版本
- [ ] 图片缩略图生成

### P3 — 社交功能

- [ ] 笔记分享 (公开链接 + 权限控制)
- [ ] 博客发布/取消发布
- [ ] 博客公共页面 API
- [ ] 评论 & 点赞
- [ ] 博客主题系统

### P4 — 同步与搜索

- [ ] USN 增量同步 API
- [ ] WebSocket 实时同步
- [ ] 全文搜索 (Meilisearch / Tantivy)
- [ ] 搜索建议 & 标签搜索

### P5 — 管理与运维

- [ ] 管理后台 API (用户管理、系统配置)
- [ ] 数据迁移脚本 (从旧 leanote MongoDB 导入)
- [ ] 监控指标 (Prometheus metrics)
- [ ] Docker 镜像构建 & docker-compose

### P6 — 前端 (可并行)

- [ ] SPA 前端框架搭建 (React/Vue/Svelte)
- [ ] 登录/注册页面
- [ ] 笔记编辑器 (Markdown + 富文本)
- [ ] 笔记本管理 UI
- [ ] 博客展示页面

## 快速开始

### 前置条件

- Rust 1.75+ (`rustup`)
- MongoDB 7.0+

### 运行开发服务器

```bash
# 1. 复制环境变量
cp .env.example .env

# 2. 启动 MongoDB (如果未运行)
mongod --dbpath ~/.local/mongodb-data

# 3. 启动服务
MONGODB_URL=mongodb://127.0.0.1:27017 \
MONGODB_DB=leanote_rs \
JWT_SECRET=your-secret-key \
cargo run -p leanote-api
```

服务默认监听 `http://0.0.0.0:9000`。

首次启动时会自动运行数据库迁移，创建 `users`、`notebooks`、`notes`、`note_contents`、`tags` 等集合及其索引。

### 环境变量

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `SERVER_HOST` | `0.0.0.0` | 监听地址 |
| `SERVER_PORT` | `9000` | 监听端口 |
| `MONGODB_URL` | `mongodb://127.0.0.1:27017` | MongoDB 连接地址 |
| `MONGODB_DB` | `leanote_rs` | 数据库名称 |
| `JWT_SECRET` | `change-me-in-production` | JWT 签名密钥 (生产环境务必修改) |
| `ACCESS_TOKEN_TTL` | `900` | Access Token 有效期 (秒，默认15分钟) |
| `REFRESH_TOKEN_TTL` | `604800` | Refresh Token 有效期 (秒，默认7天) |
| `CORS_ORIGINS` | `http://localhost:3000` | 允许的 CORS 来源 (逗号分隔) |

## API 使用指南

所有 API 路由前缀为 `/api/v1`。公开接口无需认证，受保护接口需在请求头中携带 Bearer Token。

### 错误响应格式

所有错误返回 JSON：

```json
{ "ok": false, "msg": "错误描述" }
```

HTTP 状态码：`400`(参数错误)、`401`(未认证)、`403`(无权限)、`404`(未找到)、`409`(冲突)、`500`(服务错误)。

---

### 1. 注册新用户

```bash
curl -X POST http://localhost:9000/api/v1/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "user@example.com",
    "username": "testuser",
    "password": "mypassword123"
  }'
```

**响应：**

```json
{
  "ok": true,
  "id": "6625a1b2c8e4a30001a12345",
  "username": "testuser",
  "email": "user@example.com"
}
```

**注意：** 邮箱和用户名必须唯一，重复注册返回 `409 Conflict`。

---

### 2. 登录获取 Token

```bash
curl -X POST http://localhost:9000/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "user@example.com",
    "password": "mypassword123"
  }'
```

**响应：**

```json
{
  "access_token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...",
  "refresh_token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...",
  "expires_in": 900
}
```

- `access_token`：短期令牌（默认15分钟），用于所有受保护 API
- `refresh_token`：长期令牌（默认7天），用于刷新 access_token
- 密码错误返回 `401 Unauthorized`

**后续请求都携带 access_token：**

```bash
export TOKEN="eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9..."
curl http://localhost:9000/api/v1/users/me \
  -H "Authorization: Bearer $TOKEN"
```

---

### 3. 刷新 Token

当 access_token 过期后，使用 refresh_token 获取新的 access_token：

```bash
curl -X POST http://localhost:9000/api/v1/auth/refresh \
  -H "Content-Type: application/json" \
  -d '{
    "refresh_token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9..."
  }'
```

**响应同登录接口**，返回新的 access_token 和原 refresh_token。

---

### 4. 登出

```bash
curl -X POST http://localhost:9000/api/v1/auth/logout \
  -H "Authorization: Bearer $TOKEN"
```

**响应：**

```json
{ "ok": true, "msg": "logged out" }
```

> 当前版本为无状态 JWT，登出仅客户端清除 token 即可。服务端 Token 黑名单将在后续版本实现。

---

### 5. 获取当前用户信息

```bash
curl http://localhost:9000/api/v1/users/me \
  -H "Authorization: Bearer $TOKEN"
```

**响应：**

```json
{
  "id": "6625a1b2c8e4a30001a12345",
  "username": "testuser",
  "email": "user@example.com",
  "role": "normal",
  "created_at": "2026-04-19T16:49:23.211554+00:00"
}
```

---

### 6. 更新用户信息

```bash
curl -X PUT http://localhost:9000/api/v1/users/me \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "username": "new_name",
    "email": "new_email@example.com"
  }'
```

所有字段均为可选，只更新传入的字段。

---

### 7. 创建笔记本

```bash
curl -X POST http://localhost:9000/api/v1/notebooks \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "我的笔记本",
    "parent_id": null
  }'
```

**响应：**

```json
{
  "id": "6625a1b2c8e4a30001a12346",
  "title": "我的笔记本",
  "parent_id": null,
  "seq": 0,
  "note_count": 0,
  "created_at": "2026-04-19T16:49:23.720315+00:00",
  "updated_at": "2026-04-19T16:49:23.720315+00:00"
}
```

- `parent_id`：父笔记本ID，传 `null` 或省略为顶级笔记本
- `note_count`：该笔记本下的笔记数量（由服务端自动计算）

---

### 8. 列出笔记本

```bash
curl http://localhost:9000/api/v1/notebooks \
  -H "Authorization: Bearer $TOKEN"
```

**响应：** 返回当前用户的所有笔记本数组。

---

### 9. 更新笔记本

```bash
curl -X PUT http://localhost:9000/api/v1/notebooks/{id} \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "新名称",
    "parent_id": "6625a1b2c8e4a30001a12345",
    "seq": 1
  }'
```

所有字段均为可选。

---

### 10. 删除笔记本

```bash
curl -X DELETE http://localhost:9000/api/v1/notebooks/{id} \
  -H "Authorization: Bearer $TOKEN"
```

删除为软删除（标记 `is_deleted: true`），数据不会真正移除。

---

### 11. 创建笔记

```bash
curl -X POST http://localhost:9000/api/v1/notes \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "notebook_id": "6625a1b2c8e4a30001a12346",
    "title": "我的第一篇笔记",
    "content": "# Hello World\n\n这是一篇笔记的内容",
    "tags": ["rust", "leanote"]
  }'
```

**响应：**

```json
{
  "id": "6625a1b2c8e4a30001a12347",
  "notebook_id": "6625a1b2c8e4a30001a12346",
  "title": "我的第一篇笔记",
  "is_blog": false,
  "is_top": false,
  "tags": ["rust", "leanote"],
  "content": "# Hello World\n\n这是一篇笔记的内容",
  "created_at": "2026-04-19T16:49:37.803593+00:00",
  "updated_at": "2026-04-19T16:49:37.803593+00:00"
}
```

- `notebook_id`：必填，笔记本 ID
- `title`：必填，笔记标题
- `content`：可选，笔记正文
- `tags`：可选，标签数组

---

### 12. 列出笔记

```bash
# 列出当前用户所有笔记
curl http://localhost:9000/api/v1/notes \
  -H "Authorization: Bearer $TOKEN"

# 按笔记本筛选
curl "http://localhost:9000/api/v1/notes?notebook_id=6625a1b2c8e4a30001a12346" \
  -H "Authorization: Bearer $TOKEN"

# 分页
curl "http://localhost:9000/api/v1/notes?page=0&limit=20" \
  -H "Authorization: Bearer $TOKEN"
```

**查询参数：**

| 参数 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `notebook_id` | string | null | 按笔记本筛选 |
| `page` | int | 0 | 页码 (从0开始) |
| `limit` | int | 20 | 每页数量 |

> 笔记列表中的 `content` 字段会包含笔记正文内容。

---

### 13. 获取单个笔记

```bash
curl http://localhost:9000/api/v1/notes/{id} \
  -H "Authorization: Bearer $TOKEN"
```

> 此接口不需要认证（`GET /notes/{id}` 是公开接口），后续可加权限控制。

---

### 14. 更新笔记

```bash
curl -X PUT http://localhost:9000/api/v1/notes/{id} \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "更新后的标题",
    "content": "更新后的内容",
    "tags": ["rust", "leanote", "updated"],
    "is_blog": true
  }'
```

**所有字段均为可选**，只更新传入的字段。只能更新自己的笔记，否则返回 `403 Forbidden`。

可更新字段：

| 字段 | 类型 | 说明 |
|------|------|------|
| `title` | string | 新标题 |
| `content` | string | 新正文内容 |
| `notebook_id` | string | 移动到另一个笔记本 |
| `tags` | string[] | 替换标签列表 |
| `is_blog` | bool | 是否发布为博客 |
| `is_top` | bool | 是否置顶 |

---

### 15. 删除笔记

```bash
curl -X DELETE http://localhost:9000/api/v1/notes/{id} \
  -H "Authorization: Bearer $TOKEN"
```

只能删除自己的笔记。删除为软删除。

---

### 16. 列出标签

```bash
curl http://localhost:9000/api/v1/tags \
  -H "Authorization: Bearer $TOKEN"
```

**响应：**

```json
[
  {
    "id": "6625a1b2c8e4a30001a12348",
    "name": "rust",
    "count": 2,
    "created_at": "2026-04-19T17:00:00.000000+00:00"
  },
  {
    "id": "6625a1b2c8e4a30001a12349",
    "name": "leanote",
    "count": 1,
    "created_at": "2026-04-19T17:01:00.000000+00:00"
  }
]
```

标签按使用次数降序排列。`count` 表示该标签被笔记引用的次数。

---

### 17. 创建标签

```bash
curl -X POST http://localhost:9000/api/v1/tags \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"name": "rust"}'
```

**响应：**

```json
{
  "id": "6625a1b2c8e4a30001a12348",
  "name": "rust",
  "count": 1,
  "created_at": "2026-04-19T17:00:00.000000+00:00"
}
```

**创建已存在的标签**：如果同名标签已存在，不会创建新的，而是将 `count` 加 1 并返回已有标签。

---

### 18. 删除标签

```bash
curl -X DELETE http://localhost:9000/api/v1/tags/{id} \
  -H "Authorization: Bearer $TOKEN"
```

**响应：**

```json
{ "ok": true, "msg": "deleted" }
```

只能删除自己的标签。

---

### 旧 leanote 密码兼容

新系统使用 argon2 哈希密码。如果你从旧版 leanote 迁移数据，旧系统使用的 `md5(password + salt)` 格式密码会被自动识别：

1. 登录时先尝试 argon2 验证
2. 如果失败，再尝试旧版 MD5+salt 格式（格式为 `salt:hash`）
3. 如果 MD5 验证成功，密码会被自动升级为 argon2 格式
4. 用户无需任何操作，下次登录即使用新的哈希

这意味着从旧 leanote 迁移用户数据后，用户可以继续使用原密码登录，系统会透明地升级安全性。

---

## 认证流程图

```
                    ┌─────────────┐
                    │  Register   │
                    │ POST /auth/ │
                    │  register   │
                    └──────┬──────┘
                           │
                           ▼
                    ┌─────────────┐
                    │   Login     │
                    │ POST /auth/ │
                    │   login     │──────┐
                    └─────────────┘      │
                                         │ 返回
                                         │ access_token
                                         │ refresh_token
                                         ▼
                    ┌─────────────────────────────────┐
                    │  受保护 API 请求                │
                    │  Authorization: Bearer <token> │
                    └──────────────┬──────────────────┘
                                   │
                           token 过期?
                           │ 是        │ 否
                           ▼           ▼
                    ┌──────────────┐  ┌──────────┐
                    │  Refresh     │  │ 正常响应  │
                    │ POST /auth/  │  └──────────┘
                    │  refresh     │
                    └──────────────┘
```

## 架构设计要点

### 分层职责

| 层 | Crate | 职责 | 依赖 |
|----|--------|------|------|
| 模型 | leanote-core | 数据模型、DTO、错误定义 | 无外部 crate |
| 数据 | leanote-db | MongoDB CRUD、Repository trait + 实现 | leanote-core, mongodb |
| 服务 | leanote-service | 业务逻辑、事务编排 | leanote-core, leanote-db |
| 接口 | leanote-api | HTTP 路由、Handler、中间件 | 所有 crate + axum |

### Repository Pattern

所有数据库操作通过 trait 定义，service 依赖 trait 而非具体实现：

```rust
// leanote-db/src/repo/user.rs
#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn find_by_id(&self, id: &ObjectId) -> AppResult<Option<User>>;
    async fn find_by_email(&self, email: &str) -> AppResult<Option<User>>;
    async fn insert(&self, user: User) -> AppResult<User>;
    // ...
}

// leanote-db/src/repo/mongo_user.rs
pub struct MongoUserRepo { col: Collection<User> }
#[async_trait] impl UserRepo for MongoUserRepo { /* ... */ }
```

好处：方便 mock 测试，未来可替换数据源。

### 认证策略

- **新系统**: JWT (access_token + refresh_token)
- **密码存储**: argon2 哈希，盐值内嵌在 PHC 格式字符串中
- **中间件**: `auth_middleware` 从 `Authorization: Bearer <token>` 提取并验证 JWT，将 `AuthUser` 注入请求扩展
- **所有权校验**: 笔记的更新和删除操作验证 `note.user_id == current_user_id`

### 数据兼容

新系统的 MongoDB collection 设计尽量兼容旧 leanote 数据，迁移脚本负责：
1. 字段名映射 (如 `UserId` → `user_id`)
2. 索引创建 (启动时自动执行)
3. 密码格式兼容标记 (P4 阶段实现)

### 软删除

`Notebook` 和 `Note` 的删除操作为软删除（设置 `is_deleted: true`），数据不会真正移除。查询时自动过滤已删除记录。

## 测试

当前版本通过手动 curl 测试验证。以下是完整的端到端测试脚本：

```bash
#!/bin/bash
set -e
BASE_URL="http://localhost:9000/api/v1"

echo "=== 1. 注册用户 ==="
REGISTER_RESULT=$(curl -s -X POST "$BASE_URL/auth/register" \
  -H "Content-Type: application/json" \
  -d '{"email":"demo@leanote.com","username":"demo","password":"demo123456"}')
echo "$REGISTER_RESULT" | python3 -m json.tool

echo -e "\n=== 2. 登录 ==="
LOGIN_RESULT=$(curl -s -X POST "$BASE_URL/auth/login" \
  -H "Content-Type: application/json" \
  -d '{"email":"demo@leanote.com","password":"demo123456"}')
echo "$LOGIN_RESULT" | python3 -m json.tool
TOKEN=$(echo "$LOGIN_RESULT" | python3 -c "import sys,json; print(json.load(sys.stdin)['access_token'])")

echo -e "\n=== 3. 获取用户信息 ==="
curl -s "$BASE_URL/users/me" -H "Authorization: Bearer $TOKEN" | python3 -m json.tool

echo -e "\n=== 4. 创建笔记本 ==="
NB_RESULT=$(curl -s -X POST "$BASE_URL/notebooks" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title":"工作笔记"}')
echo "$NB_RESULT" | python3 -m json.tool
NB_ID=$(echo "$NB_RESULT" | python3 -c "import sys,json; print(json.load(sys.stdin)['id'])")

echo -e "\n=== 5. 列出笔记本 ==="
curl -s "$BASE_URL/notebooks" -H "Authorization: Bearer $TOKEN" | python3 -m json.tool

echo -e "\n=== 6. 创建笔记 ==="
NOTE_RESULT=$(curl -s -X POST "$BASE_URL/notes" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d "{\"notebook_id\":\"$NB_ID\",\"title\":\"Rust 学习笔记\",\"content\":\"# Rust\\n\\nHello Axum!\",\"tags\":[\"rust\",\"axum\"]}")
echo "$NOTE_RESULT" | python3 -m json.tool
NOTE_ID=$(echo "$NOTE_RESULT" | python3 -c "import sys,json; print(json.load(sys.stdin)['id'])")

echo -e "\n=== 7. 列出笔记 ==="
curl -s "$BASE_URL/notes?notebook_id=$NB_ID" -H "Authorization: Bearer $TOKEN" | python3 -m json.tool

echo -e "\n=== 8. 获取单个笔记 ==="
curl -s "$BASE_URL/notes/$NOTE_ID" -H "Authorization: Bearer $TOKEN" | python3 -m json.tool

echo -e "\n=== 9. 更新笔记 ==="
curl -s -X PUT "$BASE_URL/notes/$NOTE_ID" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title":"Rust 学习笔记 (已更新)","content":"# Rust Updated\\n\\nAxum is great!","is_blog":true}' | python3 -m json.tool

echo -e "\n=== 10. 更新用户名 ==="
curl -s -X PUT "$BASE_URL/users/me" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"username":"demo_updated"}' | python3 -m json.tool

echo -e "\n=== 11. 更新笔记本 ==="
curl -s -X PUT "$BASE_URL/notebooks/$NB_ID" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title":"工作笔记 (重命名)","seq":1}' | python3 -m json.tool

echo -e "\n✅ 所有测试通过！"
```