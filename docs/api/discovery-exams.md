# 发现 - 资讯聚合与考试信息接口

本模块用于采集全国各地业余无线电考试安排、考试资讯、换发证通知等公告，并通过 LLM 或专用解析器清洗为结构化资讯事件，供客户端在“发现”页按类型和地区拉取。

## 业务流程

```text
管理员配置来源
  -> 服务端抓取列表页 / RSS / 文章页，或导入微信公众号文章
  -> 保存原始文章 discovery_raw_articles
  -> LLM 或专用解析器提取资讯字段
  -> 保存 discovery_exam_events，默认 pending
  -> 管理员审核 approved
  -> 客户端按类型和地区拉取已审核资讯
```

客户端不直接访问各地网站，也不消费原始 RSS。

## 业务限制

- 客户端只能读取 `review_status=approved` 的资讯事件。
- 原始文章只用于清洗和溯源，不向客户端返回完整正文。
- 自动清洗结果必须保留 `confidence`、`llm_model`、`source_url`。
- 页面展示必须提示：`考试信息由系统聚合整理，报名与考试安排以官方原文为准。`
- 只有管理员可以配置来源、触发抓取、触发 LLM 清洗和审核发布。
- 抓取源必须由管理员配置，客户端不得提交任意 URL 触发抓取。
- 抓取必须限制超时、响应大小和协议，仅允许 `http` / `https`。
- 微信公众号来源不得设计绕过微信访问限制的抓取方式；首版优先支持管理员粘贴文章链接/正文，或接入合规授权的数据来源。

## 公共接口

### 获取资讯流列表

获取已审核通过的资讯列表。客户端可通过 `type` 订阅不同栏目，并通过 `province` / `city` 请求指定地区资讯。

- 路径：`GET /api/v1/discovery/feed`
- 认证要求：否
- 权限要求：无

#### 查询参数

| 参数名 | 类型 | 必填 | 说明 | 示例 |
|---|---|---|---|---|
| type | string | 否 | 资讯类型 | `exam_info` |
| province | string | 否 | 省份 | `四川省` |
| city | string | 否 | 城市 | `成都市` |
| source_id | string | 否 | 发布源 ID | `018f3f2c-4ef2-7a9a-9e71-8a8a7a88f001` |
| source | string | 否 | 发布源名称模糊匹配 | `CRAC` |
| exam_level | string | 否 | 考试等级，`A` / `B` / `C` | `A` |
| tag | string | 否 | 标签，匹配 `tags` 中任一标签 | `CRAC` |
| q | string | 否 | 关键词，匹配标题和摘要 | `换证` |
| page | number | 否 | 页码，默认 1 | `1` |
| page_size | number | 否 | 每页数量，默认 20，最大 100 | `20` |

`type` 可选值：

- `exam_info`：考试资讯、考试动态文章、具体考试安排
- `license_renewal`：换发证通知
- `policy`：政策公告
- `activity`：活动通知
- `other`：其他资讯

#### 响应示例

```json
{
  "code": 0,
  "message": "success",
  "data": {
    "items": [
      {
        "id": "018f3f2c-4ef2-7a9a-9e71-8a8a7a88f001",
        "content_type": "exam_info",
        "title": "业余无线电操作技术能力验证考试相关资讯",
        "province": "四川省",
        "city": null,
        "summary": "本文介绍近期考试相关安排...",
        "source_name": "CRAC 智谱考试资讯接口",
        "source_url": "https://zhipu.allspectrum.cn:9528/CRAC/crac/pages/list_detail.html?id=xxx",
        "tags": ["考试资讯"],
        "published_at": "2026-06-14T03:00:00Z",
        "fetched_at": "2026-06-14T04:00:00Z"
      }
    ],
    "total": 1,
    "page": 1,
    "page_size": 20
  }
}
```

### 获取资讯详情

- 路径：`GET /api/v1/discovery/feed/{id}`
- 认证要求：否
- 权限要求：无

详情响应会包含考试类字段；非考试资讯中这些字段可以为 `null`。

### 获取资讯增量

- 路径：`GET /api/v1/discovery/feed/updates`
- 认证要求：否
- 权限要求：无

#### 查询参数

| 参数名 | 类型 | 必填 | 说明 | 示例 |
|---|---|---|---|---|
| since | string | 是 | 上次同步时间，ISO 8601 UTC | `2026-06-14T00:00:00Z` |
| type | string | 否 | 资讯类型 | `license_renewal` |
| province | string | 否 | 省份 | `北京` |
| city | string | 否 | 城市 | `北京市` |
| source_id | string | 否 | 发布源 ID | `018f3f2c-4ef2-7a9a-9e71-8a8a7a88f001` |
| source | string | 否 | 发布源名称模糊匹配 | `重庆` |
| exam_level | string | 否 | 考试等级，`A` / `B` / `C` | `B` |
| tag | string | 否 | 标签，匹配 `tags` 中任一标签 | `换发证通知` |
| page_size | number | 否 | 最大 100，默认 50 | `50` |

### 获取考试信息列表

获取已审核通过的考试信息列表。

- 路径：`GET /api/v1/discovery/exams`
- 认证要求：否
- 权限要求：无

#### 查询参数

| 参数名 | 类型 | 必填 | 说明 | 示例 |
|---|---|---|---|---|
| province | string | 否 | 省份 | `浙江省` |
| city | string | 否 | 城市 | `杭州市` |
| source_id | string | 否 | 发布源 ID | `018f3f2c-4ef2-7a9a-9e71-8a8a7a88f001` |
| source | string | 否 | 发布源名称模糊匹配 | `四川` |
| exam_level | string | 否 | 考试等级，`A` / `B` / `C` | `A` |
| tag | string | 否 | 标签，匹配 `tags` 中任一标签 | `考试资讯` |
| status | string | 否 | 状态，`open` / `closed` / `scheduled` / `finished` / `cancelled` / `unknown` | `open` |
| q | string | 否 | 关键词，匹配标题和摘要 | `杭州` |
| page | number | 否 | 页码，默认 1 | `1` |
| page_size | number | 否 | 每页数量，默认 20，最大 100 | `20` |

#### 响应示例

```json
{
  "code": 0,
  "message": "success",
  "data": {
    "items": [
      {
        "id": "018f3f2c-4ef2-7a9a-9e71-8a8a7a88f001",
        "title": "杭州市 A 类业余无线电台操作技术能力验证考试通知",
        "province": "浙江省",
        "city": "杭州市",
        "exam_level": "A",
        "status": "open",
        "registration_start": "2026-06-20T00:00:00Z",
        "registration_end": "2026-06-30T15:59:59Z",
        "exam_time": "2026-07-12T01:30:00Z",
        "venue": "杭州市某考试点",
        "signup_url": "https://example.gov.cn/signup",
        "source_name": "浙江省无线电管理机构",
        "source_url": "https://example.gov.cn/article/123",
        "summary": "本次考试面向 A 类操作技术能力验证，报名时间为...",
        "confidence": 0.91,
        "published_at": "2026-06-14T03:00:00Z",
        "fetched_at": "2026-06-14T04:00:00Z"
      }
    ],
    "total": 1,
    "page": 1,
    "page_size": 20
  }
}
```

#### 可能错误码

- `40002`：查询参数格式错误
- `50000`：服务器内部错误

### 获取考试信息详情

获取单条已审核考试信息详情。

- 路径：`GET /api/v1/discovery/exams/{id}`
- 认证要求：否
- 权限要求：无

#### 路径参数

| 参数名 | 类型 | 必填 | 说明 |
|---|---|---|---|
| id | uuid | 是 | 考试事件 ID |

#### 响应示例

```json
{
  "code": 0,
  "message": "success",
  "data": {
    "id": "018f3f2c-4ef2-7a9a-9e71-8a8a7a88f001",
    "title": "杭州市 A 类业余无线电台操作技术能力验证考试通知",
    "province": "浙江省",
    "city": "杭州市",
    "exam_level": "A",
    "status": "open",
    "registration_start": "2026-06-20T00:00:00Z",
    "registration_end": "2026-06-30T15:59:59Z",
    "exam_time": "2026-07-12T01:30:00Z",
    "venue": "杭州市某考试点",
    "signup_url": "https://example.gov.cn/signup",
    "source_name": "浙江省无线电管理机构",
    "source_url": "https://example.gov.cn/article/123",
    "summary": "本次考试面向 A 类操作技术能力验证，报名时间为...",
    "confidence": 0.91,
    "published_at": "2026-06-14T03:00:00Z",
    "fetched_at": "2026-06-14T04:00:00Z",
    "disclaimer": "考试信息由系统聚合整理，报名与考试安排以官方原文为准。"
  }
}
```

#### 可能错误码

- `40401`：考试信息不存在或未发布
- `50000`：服务器内部错误

### 获取考试信息增量

供客户端兼容旧考试栏目轮询新考试信息，等价于 `/api/v1/discovery/feed/updates?type=exam_notice`。

- 路径：`GET /api/v1/discovery/exams/updates`
- 认证要求：否
- 权限要求：无

#### 查询参数

| 参数名 | 类型 | 必填 | 说明 | 示例 |
|---|---|---|---|---|
| since | string | 是 | 上次同步时间，ISO 8601 UTC | `2026-06-14T00:00:00Z` |
| province | string | 否 | 省份 | `浙江省` |
| page_size | number | 否 | 最大 100，默认 50 | `50` |

#### 响应示例

```json
{
  "code": 0,
  "message": "success",
  "data": {
    "items": [],
    "total": 0,
    "page": 1,
    "page_size": 50
  }
}
```

## 管理接口

### 创建考试信息来源

- 路径：`POST /api/v1/admin/discovery/exam-sources`
- 认证要求：是
- 权限要求：`admin` / `super_admin`

#### 请求示例

```json
{
  "name": "浙江省无线电管理机构",
  "url": "https://example.gov.cn/radio/exams",
  "source_type": "html",
  "province": "浙江省",
  "city": null,
  "organization": "浙江省无线电管理机构",
  "enabled": true,
  "refresh_interval_minutes": 360
}
```

`source_type` 可选值：

- `html`：普通官网/协会网站 HTML 页面
- `rss`：RSS / Atom Feed
- `api`：地区考试系统 HTTP 接口
- `wechat_official_account`：微信公众号文章来源
- `manual`：人工录入来源

#### 已知来源配置

当前迁移预置以下来源记录。它们不是全局默认来源，其他省份按同一张 `discovery_exam_sources` 表逐条配置来源；客户端查询时通过 `type`、`province`、`city` 等参数筛选资讯事件。

| 名称 | 来源类型 | 资讯类型 | 地区 | URL | 备注 |
|---|---|---|---|---|---|
| 四川省业余无线电考试订阅源 | `api` | `exam_notice` | 四川省 | `http://171.221.174.122:8090/cus?getExamProjects&cerId=` | GET；抓取时应兼容 `okhttp/3.3.0` 客户端请求头：`Host: 171.221.174.122:8090`、`Connection: Keep-Alive`、`Accept-Encoding: gzip`、`User-Agent: okhttp/3.3.0` |
| CRAC 智谱考试列表接口 | `api` | `exam_notice` | 全国 | `https://zhipu.allspectrum.cn:9528/CRAC/app/exam_exam/getExamList` | POST JSON；当前确认不需要 `Cookie`、`qm`、`mm`，请求体示例：`{"req":{"province":"","startDate":"","endDate":"","page_no":1,"page_size":10,"type":""},"req_meta":{"user_id":"0213b3b01b004cbe85cac424644688e2"}}` |
| CRAC 智谱考试资讯接口 | `api` | `exam_info` | 全国 | `https://zhipu.allspectrum.cn:9528/CRAC/app/exam_advice/examAdviceList` | POST JSON；当前确认不需要 `Cookie`、`qm`、`mm`；列表 ID 可拼接详情页：`https://zhipu.allspectrum.cn:9528/CRAC/crac/pages/list_detail.html?id={id}` |

### 触发单个来源抓取

抓取来源中的文章链接并保存到 `discovery_raw_articles`，不直接发布考试事件。  
`wechat_official_account` 来源如无合规抓取配置，不应自动抓取，应通过人工导入接口保存文章。

- 路径：`POST /api/v1/admin/discovery/exam-sources/{id}/sync`
- 认证要求：是
- 权限要求：`admin` / `super_admin`

#### 响应示例

```json
{
  "code": 0,
  "message": "success",
  "data": {
    "source_id": "018f3f2c-4ef2-7a9a-9e71-8a8a7a88f001",
    "fetched_count": 12,
    "inserted_count": 3,
    "updated_count": 0,
    "ignored_count": 9
  }
}
```

### 导入微信公众号文章

用于管理员把微信公众号文章链接和正文导入系统，再交给 LLM 清洗。

- 路径：`POST /api/v1/admin/discovery/raw-articles/import`
- 认证要求：是
- 权限要求：`admin` / `super_admin`

#### 请求参数

| 参数名 | 类型 | 必填 | 说明 | 示例 |
|---|---|---|---|---|
| source_id | uuid | 否 | 来源 ID，建议绑定到 `wechat_official_account` 来源 | `018f...` |
| title | string | 是 | 文章标题 | `某市 A 类考试通知` |
| url | string | 是 | 微信公众号文章链接或原文链接 | `https://mp.weixin.qq.com/s/...` |
| author | string | 否 | 公众号名称或作者 | `某地无线电协会` |
| published_at | string | 否 | 发布时间，ISO 8601 UTC | `2026-06-14T03:00:00Z` |
| clean_text | string | 是 | 管理员复制的正文纯文本 | `根据工作安排...` |

#### 请求示例

```json
{
  "source_id": "018f3f2c-4ef2-7a9a-9e71-8a8a7a88f001",
  "title": "某市 A 类业余无线电台操作技术能力验证考试通知",
  "url": "https://mp.weixin.qq.com/s/example",
  "author": "某地无线电协会",
  "published_at": "2026-06-14T03:00:00Z",
  "clean_text": "根据工作安排，现组织 A 类业余无线电台操作技术能力验证考试..."
}
```

#### 响应示例

```json
{
  "code": 0,
  "message": "success",
  "data": {
    "id": "018f3f2c-4ef2-7a9a-9e71-8a8a7a88f002",
    "extraction_status": "pending"
  }
}

```

#### 可能错误码

- `40001`：缺少必填参数
- `40002`：文章正文过短或 URL 格式错误
- `40901`：文章已存在

### 获取待清洗文章

- 路径：`GET /api/v1/admin/discovery/raw-articles?status=pending&page=1&page_size=20`
- 认证要求：是
- 权限要求：`viewer` / `admin` / `super_admin`

### 触发文章 LLM 清洗

对单篇文章调用 LLM，提取结构化考试事件。

- 路径：`POST /api/v1/admin/discovery/raw-articles/{id}/extract`
- 认证要求：是
- 权限要求：`admin` / `super_admin`

#### LLM 输出要求

LLM 必须输出 JSON，不允许输出 Markdown：

```json
{
  "is_exam_notice": true,
  "title": "杭州市 A 类业余无线电台操作技术能力验证考试通知",
  "province": "浙江省",
  "city": "杭州市",
  "exam_level": "A",
  "status": "open",
  "registration_start": "2026-06-20T00:00:00Z",
  "registration_end": "2026-06-30T15:59:59Z",
  "exam_time": "2026-07-12T01:30:00Z",
  "venue": "杭州市某考试点",
  "signup_url": "https://example.gov.cn/signup",
  "summary": "本次考试面向 A 类操作技术能力验证，报名时间为...",
  "confidence": 0.91
}
```

如果文章不是考试通知：

```json
{
  "is_exam_notice": false,
  "reason": "文章为政策新闻，不包含具体考试安排",
  "confidence": 0.88
}
```

### 审核考试事件

- 路径：`PATCH /api/v1/admin/discovery/exams/{id}/review`
- 认证要求：是
- 权限要求：`admin` / `super_admin`

#### 请求示例

```json
{
  "review_status": "approved"
}
```

`review_status` 可选值：

- `pending`
- `approved`
- `rejected`

## 数据字段说明

### 原始文章 `discovery_raw_articles`

| 字段 | 说明 |
|---|---|
| title | 文章标题 |
| url | 原文链接 |
| raw_content | 原始 HTML 或 Feed 内容 |
| clean_text | 提取后的正文纯文本 |
| content_hash | 正文哈希，用于去重 |
| extraction_status | LLM 清洗状态 |

### 结构化考试事件 `discovery_exam_events`

| 字段 | 说明 |
|---|---|
| article_id | 来源文章 |
| title | 考试通知标题 |
| province / city | 地区 |
| exam_level | A / B / C |
| registration_start / registration_end | 报名时间 |
| exam_time | 考试时间 |
| venue | 考试地点 |
| signup_url | 报名链接 |
| source_url | 官方原文链接 |
| confidence | LLM 结构化置信度 |
| review_status | 审核状态 |
