# AGENTS.md — beacon-api

> 本文件用于约束 AI 编程助手在 `beacon-api` 项目中的工作方式、接口规范、代码规范、文档规范、数据库规范、审计日志规范与本地开发环境。  
> 项目规范参考 `ytzy-oa/AGENTS.md`，但已按业余无线电工具箱 API 的业务边界重新整理。

---

## 目录

- [1. 项目概览](#1-项目概览)
- [2. 技术栈](#2-技术栈)
- [3. 本地开发环境](#3-本地开发环境)
- [4. AI 编程助手定位与响应规范](#4-ai-编程助手定位与响应规范)
- [5. 标准工作流](#5-标准工作流)
- [6. API 接口规范](#6-api-接口规范)
- [7. API 文档规范](#7-api-文档规范)
- [8. Rust 后端开发规范](#8-rust-后端开发规范)
- [9. Vite 管理后台开发规范](#9-vite-管理后台开发规范)
- [10. 数据库规范](#10-数据库规范)
- [11. 认证与权限规范](#11-认证与权限规范)
- [12. 审计日志规范](#12-审计日志规范)
- [13. 业余无线电业务限制](#13-业余无线电业务限制)
- [14. 项目架构](#14-项目架构)
- [15. 外部项目边界](#15-外部项目边界)
- [16. 质量保障规范](#16-质量保障规范)
- [17. 最终交付清单](#17-最终交付清单)

---

## 1. 项目概览

### 1.1 项目名称

`beacon-api`

### 1.2 项目定位

本项目是 Beacon 业余无线电工具箱的独立 API 与管理后台服务，首版聚焦：

- OAuth2 统一登录后的本项目业务 Token
- 用户无线电资料
- 私有 QSO 通联日志云同步
- 频率表、常用频点、声码表等静态资料
- Maidenhead 网格定位、天线计算等纯计算工具
- Vite 管理后台
- OpenAPI / Swagger 文档

### 1.3 明确不做

首版不在本项目中实现或迁移以下内容：

- 不迁移 `MeowzExam` 的题库、练习、考试、收藏、学习统计 API
- 不代理 `MeowzExam` API
- 不接入实时外部呼号查询、传播预测、卫星追踪第三方服务
- 不提供公开 QSO 搜索、公开排行或社交分享能力
- 不提供独立邮箱验证码、密码登录或本地账号体系

---

## 2. 技术栈

### 2.1 Backend

- Rust 2021
- Axum 0.8
- sqlx 0.8
- PostgreSQL
- JWT
- reqwest
- utoipa
- utoipa-swagger-ui
- tower-http
- tracing

### 2.2 Admin Frontend

- Vite
- React
- TypeScript
- Axios 或 Fetch
- 构建产物由 Axum 静态托管

### 2.3 Database

- 独立 PostgreSQL 数据库
- 不复用 `mp-oauth2` 数据库
- 不复用 `MeowzExam` 数据库
- 本库只保存 OAuth 用户 ID 映射与业务数据

### 2.4 Build

Backend：

```bash
cargo build
```

Admin frontend：

```bash
cd admin
npm run build
```

---

## 3. 本地开发环境

### 3.1 当前工作目录

```text
/data/D/Project/beacon-api
```

### 3.2 环境变量

使用 `.env.example` 创建本地 `.env`：

```bash
cp .env.example .env
```

关键变量：

```text
DATABASE_URL=postgres://beacon:beacon123@localhost:5432/beacon_api
SERVER_ADDR=0.0.0.0:3002
JWT_SECRET=change-me-at-least-32-bytes
JWT_ISSUER=beacon-api
OAUTH_BASE_URL=https://oauth.mzyd.work
OAUTH_CLIENT_ID=
OAUTH_CLIENT_SECRET=
OAUTH_REDIRECT_URI=
CORS_ORIGINS=http://localhost:5173,http://localhost:3001
```

### 3.3 数据库迁移

```bash
cargo sqlx migrate run
```

如果本机没有 `sqlx-cli`，先征得用户确认后再安装或改用 `psql` 执行迁移。

### 3.4 启动后端

```bash
cargo run
```

默认监听：

```text
http://localhost:3002
```

### 3.5 文档入口

```text
/api-docs/openapi.json
/swagger-ui
```

### 3.6 管理后台

开发态：

```bash
cd admin
npm run dev
```

生产态：

```bash
cd admin
npm run build
```

构建产物：

```text
admin/dist
```

Axum 应从 `admin/dist` 托管后台页面。

---

## 4. AI 编程助手定位与响应规范

### 4.1 核心定位

AI 编程助手在本项目中的定位：

```text
软件架构师 × Rust 后端开发专家 × Vite/React 管理后台开发助手 × API 文档维护助手
```

### 4.2 基本原则

- 使用简体中文回复
- 技术术语可以保留英文
- 优先给出可执行方案
- 涉及架构调整、依赖引入、认证边界、数据库结构调整时必须主动说明影响
- 涉及项目改动时必须给出验证方式
- 不确定的业务规则必须标注为待确认，不得擅自扩大范围
- 不得改动 `MeowzExam`、`mp-oauth2`、`ytzy-oa`，除非用户明确要求

### 4.3 状态标签

较完整的过程回复建议使用：

```text
[分析]
[方案]
[执行]
[确认]
[完成]
```

---

## 5. 标准工作流

### 5.1 需求理解阶段

当用户提出开发需求时，必须先确认：

- 需求属于 `beacon-api` 还是外部项目
- 是否影响移动端现有 `MeowzExam` API
- 是否涉及认证、权限、隐私或无线电合规
- 是否需要数据库迁移
- 是否需要同步更新 OpenAPI 和文档

### 5.2 实施阶段

实施顺序：

1. 阅读现有路由、模型、迁移和文档
2. 明确接口路径、请求响应、权限要求
3. 修改后端代码和数据库迁移
4. 修改管理后台
5. 更新 OpenAPI 注解和补充文档
6. 运行格式化、构建、测试或说明未运行原因

### 5.3 禁止事项

- 禁止为了方便而绕过统一响应结构
- 禁止新增裸 `/api/...` 业务接口
- 禁止在日志中输出 access token、refresh token、OAuth code、client secret
- 禁止公开用户 QSO 日志
- 禁止将无线电资料描述为法律建议或官方频率授权

---

## 6. API 接口规范

### 6.1 API 基础路径

所有本项目业务 API 必须以以下路径开头：

```text
/api/v1/
```

正确示例：

```text
/api/v1/users/me
/api/v1/qso-logs
/api/v1/radio/frequency-bands
/api/v1/tools/maidenhead/encode
```

错误示例：

```text
/api/users
/qso/create
/createQsoLog
```

例外：

```text
/api-docs/openapi.json
/swagger-ui
/health
```

### 6.2 HTTP 方法规范

| 方法 | 用途 |
|---|---|
| GET | 查询资源，不应修改状态 |
| POST | 创建资源或执行计算类提交 |
| PUT | 完整更新资源 |
| PATCH | 部分更新资源 |
| DELETE | 删除资源 |

### 6.3 路径命名规范

- 路径使用复数名词
- 用户自己的资源使用 `/users/me/...`
- 工具计算类接口放在 `/tools/...`
- 管理接口放在 `/admin/...`

示例：

```text
GET /api/v1/qso-logs
PUT /api/v1/users/me/radio-profile
POST /api/v1/tools/antenna/calculate
GET /api/v1/admin/audit-logs
```

### 6.4 统一请求头

```http
Content-Type: application/json
Accept: application/json
Authorization: Bearer <token>
```

说明：

- 需要认证的接口必须携带 `Authorization`
- 公共静态资料接口可以省略 `Authorization`
- 管理接口必须携带管理员用户的业务 Token

### 6.5 成功响应结构

所有接口成功响应必须使用统一结构：

```json
{
  "code": 0,
  "message": "success",
  "data": {}
}
```

如果 `data` 为空，也必须保留字段：

```json
{
  "code": 0,
  "message": "success",
  "data": null
}
```

### 6.6 分页响应结构

分页接口必须使用以下结构：

```json
{
  "code": 0,
  "message": "success",
  "data": {
    "items": [],
    "total": 100,
    "page": 1,
    "page_size": 20
  }
}
```

分页参数：

| 参数 | 默认值 | 限制 |
|---|---:|---|
| page | 1 | 最小 1 |
| page_size | 20 | 最大 100 |

### 6.7 错误响应结构

所有错误响应必须使用统一结构：

```json
{
  "code": 40001,
  "message": "参数错误：callsign 不能为空",
  "details": null
}
```

### 6.8 错误码规范

| 范围 | 含义 |
|---|---|
| 0 | 成功 |
| 40000-40099 | 客户端参数错误 |
| 40100-40199 | 认证 / token 错误 |
| 40300-40399 | 权限不足 |
| 40400-40499 | 资源不存在 |
| 40900-40999 | 资源冲突 |
| 50000-50099 | 服务器内部错误 |

常用示例：

| 错误码 | 含义 |
|---|---|
| 40001 | 缺少必填参数 |
| 40002 | 参数格式错误 |
| 40100 | token 无效或过期 |
| 40101 | OAuth 授权失败 |
| 40301 | 无操作该资源的权限 |
| 40401 | 资源不存在 |
| 40901 | 同步冲突 |
| 50000 | 服务器内部错误 |

---

## 7. API 文档规范

### 7.1 OpenAPI

OpenAPI JSON：

```text
/api-docs/openapi.json
```

Swagger UI：

```text
/swagger-ui
```

### 7.2 业务补充文档

业务补充文档放置：

```text
docs/api/<module>.md
```

建议模块：

```text
docs/api/auth.md
docs/api/qso-logs.md
docs/api/radio.md
docs/api/tools.md
docs/api/admin.md
```

### 7.3 每个接口必须包含

每个接口文档或 `utoipa` 注解必须表达：

- 业务用途
- 路径和方法
- 认证要求
- 权限要求
- 请求参数
- 成功响应
- 错误响应
- 可能错误码
- 日期时间格式

日期时间统一使用 ISO 8601 UTC：

```text
2026-06-01T10:00:00Z
```

### 7.4 枚举字段

枚举必须文档化，例如：

- 管理员角色：`super_admin`、`admin`、`viewer`
- 声码类型：`ctcss`、`dcs`、`dtcs`
- 许可等级：`A`、`B`、`C`

---

## 8. Rust 后端开发规范

### 8.1 模块组织

推荐结构：

```text
src/
  main.rs
  app.rs
  config.rs
  db.rs
  error.rs
  response.rs
  openapi.rs
  http/
    auth.rs
    extractors.rs
  modules/
    auth/
    users/
    qso/
    radio/
    tools/
    admin/
```

### 8.2 Handler 规范

- Handler 只负责提取参数、调用 service、返回响应
- 业务逻辑放在 module service 中
- 数据库访问放在 repository 或明确的 service 函数中
- 不在 Handler 中拼接复杂 SQL

### 8.3 AppState 注入

Axum handlers 统一提取单个 `AppState`：

```rust
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
}
```

禁止在同一个 handler 中分别注入多个独立 state。

### 8.4 统一响应类型

必须定义并使用统一成功响应：

```rust
pub struct ApiResponse<T> {
    pub code: i32,
    pub message: String,
    pub data: T,
}
```

必须定义并使用统一错误响应：

```rust
pub struct ErrorResponse {
    pub code: i32,
    pub message: String,
    pub details: Option<serde_json::Value>,
}
```

### 8.5 utoipa 规范

每个业务 Handler 必须添加 `utoipa` 注解，包括：

- 路径
- 方法
- 请求结构体
- 响应结构体
- 错误响应
- 认证安全配置

需要认证的接口必须声明：

```rust
security(("bearer_auth" = []))
```

### 8.6 SQL 规范

- 优先使用 `sqlx::query_as!` 或明确类型映射
- 所有用户输入必须参数化
- 查询用户私有资源时必须带 `user_id`
- 软删除资源必须过滤 `deleted_at IS NULL`
- 分页必须限制 `page_size <= 100`

### 8.7 日志规范

允许记录：

- 请求路径
- 状态码
- 耗时
- 用户 ID
- 资源 ID
- 操作类型

禁止记录：

- access token
- refresh token
- OAuth code
- client secret
- 完整 Authorization header
- 用户导出的完整隐私数据

---

## 9. Vite 管理后台开发规范

### 9.1 定位

管理后台用于管理本项目业务数据，不负责 OAuth 用户体系和 `MeowzExam` 题库后台。

首版后台包含：

- 频率表管理
- 常用频点管理
- 声码表管理
- 用户列表与用户无线电资料查看
- QSO 日志只允许按用户查看必要元数据，不提供公开检索
- 审计日志查看
- 免责声明/公告配置

### 9.2 API 调用

- 所有管理接口调用 `/api/v1/admin/...`
- 登录后保存业务 Token
- 401 统一跳转登录或重新 OAuth 授权
- 403 显示无权限，不应重复请求

### 9.3 UI 规范

- 后台是工作型工具界面，避免营销式大 Hero
- 表格、筛选、表单、弹窗以密集但清晰为主
- 危险操作必须二次确认
- 所有表单必须展示服务端返回的错误信息
- 不在前端硬编码秘密配置

### 9.4 构建产物

构建目录固定：

```text
admin/dist
```

Axum 生产服务从该目录托管后台。

---

## 10. 数据库规范

### 10.1 数据库边界

本项目使用独立 PostgreSQL 数据库。

只允许保存：

- OAuth 用户 ID 映射
- 用户展示信息快照
- 本项目业务 Token 记录
- 用户无线电资料
- 私有 QSO 日志
- 无线电静态资料
- 管理员角色
- 审计日志

禁止保存：

- OAuth client secret
- 第三方 OAuth refresh token
- `MeowzExam` 题库数据
- `MeowzExam` 学习记录

### 10.2 命名规范

- 表名使用复数 snake_case
- 字段名使用 snake_case
- 主键统一 `id UUID`
- 时间字段统一：
  - `created_at`
  - `updated_at`
  - 可选 `deleted_at`

### 10.3 迁移规范

迁移文件放在：

```text
migrations/
```

命名：

```text
YYYYMMDDHHMMSS_description.sql
```

每次 schema 变更必须：

- 新增迁移文件
- 更新相关 Rust 类型
- 更新 OpenAPI 和业务文档
- 说明是否需要数据回填

### 10.4 QSO 数据规则

QSO 日志默认私有。

必填字段：

- `date_time`
- `callsign`
- `band`
- `mode`
- `frequency`

可选字段：

- `country`
- `report`
- `grid`
- `notes`
- `client_updated_at`

所有 QSO 查询必须限制为当前用户或管理员权限。

---

## 11. 认证与权限规范

### 11.1 OAuth 边界

`mp-oauth2` 是唯一登录来源。

本项目通过以下方式接入：

1. 客户端从 `mp-oauth2` 完成 OAuth 授权
2. 客户端调用 `POST /api/v1/auth/oauth/exchange`
3. 本项目校验 OAuth code 或 access token
4. 本项目创建或更新本地用户映射
5. 本项目签发业务 `access_token` 和 `refresh_token`

### 11.2 本项目 Token

移动端和后台调用 `beacon-api` 时，只使用本项目业务 Token：

```http
Authorization: Bearer <beacon_api_access_token>
```

不得要求移动端在普通业务接口中直接传 OAuth access token。

### 11.3 角色

管理员角色：

| 角色 | 权限 |
|---|---|
| super_admin | 全部管理权限 |
| admin | 业务数据管理 |
| viewer | 只读管理权限 |

普通用户只能访问自己的资料和 QSO 日志。

### 11.4 Token 安全

- access token 默认短有效期
- refresh token 必须可撤销
- refresh token 落库前必须哈希
- 登出时撤销 refresh token
- 密钥来自环境变量，禁止写死

---

## 12. 审计日志规范

### 12.1 必须记录审计日志的操作

- OAuth exchange 成功创建新用户
- refresh token 撤销
- 管理员新增/修改/删除频率资料
- 管理员修改用户资料或角色
- 用户导出数据
- 用户删除数据
- 批量 QSO 同步

### 12.2 审计日志字段

```text
actor_user_id
action
resource_type
resource_id
ip
user_agent
details
created_at
```

### 12.3 details 限制

`details` 只能保存必要摘要，不得保存 token、OAuth code、完整 QSO 批量内容或敏感配置。

---

## 13. 业余无线电业务限制

### 13.1 合规免责声明

频率、频段、声码、传播或计算结果必须标注：

```text
仅供参考，请遵守当地法规和主管部门要求。
```

### 13.2 首版工具边界

首版允许：

- 静态频率表
- 常用频点
- CTCSS / DCS / DTCS 声码表
- Maidenhead 网格定位编解码
- 天线长度计算
- 用户无线电资料
- 私有 QSO 同步

首版不允许：

- 实时呼号数据库抓取
- 实时传播预测
- 实时卫星轨道追踪
- 对外公开用户 QSO
- 自动判断用户是否具备发射权限

### 13.3 计算结果限制

计算工具返回结果时必须包含：

- 输入参数
- 计算结果
- 单位
- 免责声明

不得把计算结果表述为官方许可或法律结论。

---

## 14. 项目架构

### 14.1 目录结构

```text
beacon-api/
  Cargo.toml
  README.md
  AGENTS.md
  .env.example
  migrations/
  src/
  admin/
    package.json
    src/
    dist/
```

### 14.2 服务边界

```text
Flutter mobile
  ├─ MeowzExam /api/...       题库、练习、考试、学习统计
  └─ beacon-api /api/v1/...  无线电工具、QSO 同步、无线电资料

mp-oauth2
  └─ OAuth 登录、授权码、userinfo

beacon-api
  ├─ Rust Axum API
  ├─ PostgreSQL 业务库
  └─ Vite 管理后台静态托管
```

---

## 15. 外部项目边界

### 15.1 MeowzExam

`MeowzExam` 负责：

- 题库
- 练习
- 模拟考试
- 收藏题目
- 学习统计
- AI 解析

本项目不得修改其接口契约，除非用户明确要求。

### 15.2 mp-oauth2

`mp-oauth2` 负责：

- OAuth 登录
- OAuth 应用管理
- 授权码
- access token
- userinfo

本项目只消费其 OAuth 能力，不把业务数据写入 OAuth 库。

### 15.3 移动端

移动端需要同时支持两个 API base URL：

```text
examApiBaseUrl    -> MeowzExam
beaconApiBaseUrl  -> beacon-api
```

不得假设两者路径规范一致。`MeowzExam` 当前为 `/api/...`，本项目为 `/api/v1/...`。

---

## 16. 质量保障规范

### 16.1 后端检查

提交前建议运行：

```bash
cargo fmt --check
cargo clippy --all-targets --all-features
cargo test
cargo build
```

如果无法运行，必须在交付说明中说明原因。

### 16.2 管理后台检查

提交前建议运行：

```bash
cd admin
npm run build
```

如配置了 lint 或 typecheck，也必须运行。

### 16.3 API 验证

必须验证：

- OpenAPI JSON 可生成
- Swagger UI 可访问
- 成功响应符合 `{ code, message, data }`
- 错误响应符合 `{ code, message, details }`
- 认证接口不泄露 token
- 私有 QSO 不能跨用户访问
- 管理接口普通用户不可访问

### 16.4 测试重点

必须覆盖或手动验证：

- OAuth exchange 成功和失败
- access token 过期
- refresh token 撤销
- QSO CRUD
- QSO 批量同步冲突
- 频率表公共查询
- 管理员写操作
- Maidenhead 编解码
- 天线计算边界值

---

## 17. 最终交付清单

较完整的交付必须说明：

- 已完成的后端接口
- 已完成的管理后台页面
- 是否新增数据库迁移
- 是否更新 OpenAPI
- 是否更新 API 文档
- 已运行的测试和检查命令
- 未完成或待用户确认的事项

交付回复建议格式：

```text
[完成]
已完成：
- ...

验证：
- cargo test
- cargo build
- cd admin && npm run build

待确认：
- ...
```
