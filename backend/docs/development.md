# 本地开发与验证

导航：[开发与验证](#准备工具与平台登记)｜[构建、部署与恢复](#构建部署与恢复)

本指南在独立 `saas-work-orders` 仓库内执行命令。前端由平台 qiankun 宿主加载，后端运行 Rust，PostgreSQL 使用工单专属数据库。先阅读[项目入口](../../README.md)确认目录与接口边界。

## 准备工具与平台登记

安装 Node.js 24.22.1、npm 11.16.0、Rust 1.97.0，并准备独立空库、NOLOGIN owner 和受限 LOGIN 运行账号。先以 owner 权限与单独的 `WORK_ORDERS_DATABASE_URL` 执行 `cargo run --locked --bin work-orders-migrate` 建立当前 `0001` 基线，再授予运行账号 CONNECT、schema USAGE、业务 DML 与核验所需 SELECT/EXECUTE；不给予数据库 CREATE/TEMP、schema CREATE、owner membership 或迁移历史写权限。确认 `node --version` 与 `npm --version` 使用同一套 Node 环境；Windows 的 PATH 可能优先选中其他软件附带的旧 Node。

平台需先运行，并完成以下登记。`manifests` 是人工配置参考，不是自动执行或自动授权脚本。

1. 按 [bootstrap.manifest.json](../manifests/bootstrap.manifest.json)登记 `work-orders`，基础路径 `/micro/work-orders`，入口 `http://127.0.0.1:3013/index.html`，类型 `HTML`、模式 `TRUSTED`。
2. 创建机密客户端并绑定该应用。把平台生成的 client ID 和只显示一次的 secret 保存到后端私有配置；客户端显示名称不保证等于 client ID。
3. 创建工单菜单、`ticket:read/create/update/delete/export` 与 `notification:publish` 功能权限。为测试用户分配应用、菜单和对应资源动作的功能权限；可见菜单不等于有业务权限。
4. 需要分配处理人时，确保平台受控成员目录可以查询所需组织的有效直接成员。需要发送提醒时，配置通知发布授权与平台通知能力。

## 启动 Rust API

在 `backend/` 中执行，替换尖括号内容。程序不读取环境模板文件，环境变量必须进入实际 Rust 进程。

```powershell
$env:NODE_ENV='development'
$env:WORK_ORDERS_DATABASE_URL='postgresql://<账号>:<URL编码密码>@127.0.0.1:5432/work_orders'
$env:WORK_ORDERS_HOST='127.0.0.1'
$env:WORK_ORDERS_PORT='3004'
$env:WORK_ORDERS_ALLOWED_ORIGINS='http://127.0.0.1:3000'
$env:PLATFORM_API_ORIGIN='https://console.saas.test:24444'
$env:PLATFORM_CLIENT_ID='<独立APP_RESOURCE服务ID>'
$env:PLATFORM_CLIENT_SECRET='<后端私有密钥>'
$env:PLATFORM_AUTHORIZATION_MODE='canonical'
$env:PLATFORM_IDENTITY_ISSUER='https://auth.saas.test'
# 与平台已审核 platform_resource_bindings 相同；以下 scope 名称仅为示例。
$env:PLATFORM_RESOURCE_SCOPE_BINDINGS='{"ticket:read":"work-orders:read","ticket:export":"work-orders:export","ticket:create":"work-orders:create","ticket:update":"work-orders:update","ticket:delete":"work-orders:delete"}'
cargo run --locked
```

按真实平台地址替换 `3000`。`localhost` 与 `127.0.0.1` 是不同来源。开发仅允许回环 HTTP，远程连接使用 HTTPS；内网主机名的 HTTP 也不会自动放行。API 不接受平台数据库 URL 作为业务库。

正常启动只读核验现有迁移历史、checksum 和结构指纹，再提供受保护 API；空库、缺少历史或不匹配基线均拒绝，不接管旧库或自动执行 DDL。`GET /work-orders-api/health/live` 只验证进程；`/health/ready` 或 `/health` 检查业务库与迁移，不验证用户的全部权限。

## 启动 qiankun 前端

另开终端进入 `frontend/`：

```powershell
npm ci --ignore-scripts --no-audit --no-fund
$env:WORK_ORDERS_ALLOWED_HOST_ORIGINS='http://127.0.0.1:3000'
$env:WORK_ORDERS_API_BASE='http://127.0.0.1:3004/work-orders-api'
npm run dev
```

开发服务监听 `127.0.0.1:3013`，提供与发布相同的 qiankun UMD。源码修改后刷新平台宿主页。通过平台菜单或 `/micro/work-orders` 进入；直接打开 `3013/index.html` 只会获取入口文件，没有平台身份不会挂载。

前端 `WORK_ORDERS_ALLOWED_HOST_ORIGINS` 控制宿主白名单，后端 `WORK_ORDERS_ALLOWED_ORIGINS` 控制业务 API 请求来源。qiankun 在平台页面中运行，请求的 `Origin` 是平台 origin。Rust 与 Node 配置均要求显式来源，拒绝缺失、空值、`null` 与通配符；上述设置与平台真实地址必须一致。

若平台已经配置 `/work-orders-api` 代理，可把前端 API 地址改成 `/work-orders-api`。代理请求仍可能转发 `Origin`，API 的来源白名单继续设置为真实平台来源。浏览器请求不带平台 Cookie，由 SDK 使用当前应用 token。

## 常规检查

在仓库根运行独立输入与构建上下文检查：

```powershell
node .github/scripts/check-inputs.mjs
node --test .github/tests/repository-structure.mjs
```

在 `frontend/` 运行：

```powershell
npm test
npm run build -- --allowed-host-origin https://platform.example.com --api-base /work-orders-api
```

在 `backend/` 运行：

```powershell
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked --lib
cargo clippy --locked --all-targets -- -D warnings
```

CI 使用相同的 Node/Rust 版本，执行前端测试、实际产物门禁、输入检查、Node 兼容测试、Rust 格式/check/lib test/clippy，并构建前后端镜像；授权单元测试同时验证默认 Rust 监听与显式 Node 监听模式。现有工作流没有执行数据库专项测试，也没有发布镜像或部署生产。构建依赖摘要变化必须审阅来源并更新锁定记录，不能仅为消除检查错误重写摘要。

某些 Windows 主机限制 Rust 测试可执行文件接受本机 TCP 连接，会使授权 HTTP fixture 超时。已确认这一环境时，可在当前终端显式选择专有 Node HTTP 监听：

```powershell
$env:WORK_ORDERS_TEST_NODE=(Get-Command node).Source
cargo test --locked --lib -- --test-threads=1
Remove-Item Env:WORK_ORDERS_TEST_NODE
```

该测试辅助进程只监听随机回环端口，用 stdin/stdout 把请求转到原 Axum Router，再由正式 reqwest 客户端接收真实 HTTP 响应；授权逻辑、状态、响应体上限、期限与断言不变。串行运行避免多个辅助进程在繁忙 Windows 主机上争用短超时预算。不修改防火墙、代理、生产代码或系统环境，也不自动切换监听方式。测试结束关闭自有子进程。

## 隔离数据库专项测试

`backend/tests/read_contracts.rs`、`write_contracts.rs`、`member_contracts.rs`、`reminder_contracts.rs`、`migrations.rs` 包含真实 PostgreSQL + 受控平台 HTTP fixture 测试，均有默认忽略项。它们不是对真实平台的端到端测试。

测试要求显式的 `CI_TEST_POSTGRES_OWNER=ci-<标识>`，数据库 URL 主机必须精确为 `<owner>-postgres`，初始数据库为 `/postgres`；账号要有创建和清理随机测试库的权限。配置专属、可丢弃的测试实例与匹配 DNS 后，按具体测试目标运行，例如：

```powershell
$env:CI_TEST_POSTGRES_OWNER='ci-work-orders'
$env:TEST_DATABASE_URL='postgresql://<测试管理员>:<URL编码密码>@ci-work-orders-postgres:5432/postgres'
cargo test --locked --test read_contracts -- --ignored --test-threads=1
cargo test --locked --test write_contracts -- --ignored --test-threads=1
cargo test --locked --test member_contracts -- --ignored --test-threads=1
cargo test --locked --test reminder_contracts -- --ignored --test-threads=1
```

迁移专项还会调用保留的 Node 迁移驱动，先在 `backend/` 用当前 Node 执行 `npm ci --ignore-scripts --no-audit --no-fund`，再运行 `cargo test --locked --test migrations -- --ignored --test-threads=1`。不要把业务库或平台库作为测试管理员入口，不要去掉测试的归属校验。

保留 Node 兼容测试的命令是 `npm test`，对应 `node --test tests/*.test.mjs`；先在 `backend/` 安装锁定依赖。其中 API 测试可读取 `WORK_ORDERS_TEST_DATABASE_URL`、`TEST_DATABASE_URL` 或仓库根被忽略的 `.env.test`。它们测试历史 Node 模块，不证明 Rust 正式服务通过。未配置数据库而跳过的用例要单独记录。

## 平台联调验收

使用普通用户分别验证列表、详情、创建、分配处理人、合法状态转换、带版本更新、软删除、CSV 和提醒。再验证没有功能权限、跨租户、组织上限、切组织、撤权、令牌更新/过期和卸载后的迟到响应。只有 `create` 权限的用户应能进入独立创建路由，不能据此读取列表。

模拟写入丢失响应时，按 [API 契约](../API.md)恢复原始事件；不要改键补发。构建与单元测试不能代替这一步，联调记录应注明平台、入口版本、网关配置、用户授权和数据库测试范围。

## 构建、部署与恢复

工单独立部署 API、静态前端和专属 PostgreSQL。平台及其网关已经存在；本仓库 Compose 不启动平台、不创建机密客户端，也不自动配置应用授权。

### 构建不可变镜像

在仓库根执行，替换版本、宿主和公开 API 地址：

```powershell
docker build -t saas-work-orders-api:2.0.1 backend
docker build --build-arg APP_CODE=work-orders --build-arg APP_VERSION=2.0.1 --build-arg HOST_ORIGIN=https://platform.example.com --build-arg API_BASE=/work-orders-api -t saas-work-orders-web:2.0.1 frontend
```

后端 Docker 使用 Rust 1.97.0 构建，运行镜像只含 Rust 二进制与系统运行依赖；前端使用 Node 24.22.1 构建、非 root nginx 在 8080 提供 `dist/`。`APP_CODE`、`APP_VERSION`、`HOST_ORIGIN`、`API_BASE` 是前端构建公开输入，任何客户端 secret、数据库连接或平台会话都不得传入这些参数。静态镜像渲染器要求 HTTPS，回环 HTTP 只用于本地 Vite 开发构建。

生产发布使用自己审核的基础镜像及 registry，记录源码版本、构建记录和镜像摘要。Compose 镜像变量填写不可变摘要。当前 CI 只测试和构建镜像，没有自动推送、自动登记入口或上线步骤。

### 不可变本地候选与产物门禁

生产静态构建沿用 `deploy/build-static.mjs` 的四字段输入和 HTTPS 校验。候选工具先在受控临时目录构建并运行门禁，再独占创建新版本目录，完成校验后最后写入 `candidate.json`；同名版本即使只有空目录也拒绝覆盖。工具不配置平台入口、不修改现有 nginx、不启动服务、不修改数据库或容器。

本轮已生成的本地候选使用明确的回环 HTTP 宿主，不能作为生产 HTTPS 部署包。在 `frontend/` 中复核当前候选：

```powershell
npm run release:check -- deploy/micro-apps/work-orders/versions/2.0.1-qiankun/html
```

目录为 `frontend/deploy/micro-apps/work-orders/versions/2.0.1-qiankun/`，包含 `html/`、`public-config.json` 与 `candidate.json`。`--local` 只允许回环 HTTP 宿主及本机 API 地址/路径，不生成生产 `nginx.conf`；候选元数据标记 `localCandidate: true`、`deployed: false`。该目录由 Git 忽略，需要单独保留或打包交付。

生成下一份候选时必须使用尚未存在的新版本，不要重新生成上面的已有版本。下面的 PowerShell 示例附加本机时间作为新版本后缀；若发生同名，工具仍会拒绝覆盖：

```powershell
$newVersion='2.0.1-qiankun-' + (Get-Date -Format 'yyyyMMddHHmmss')
npm run release:candidate -- --local --version $newVersion --host-origin http://127.0.0.1:3000 --api-base /work-orders-api
```

旧 `2.0.0-qiankun` 候选保留原字节；由于前端 package 与工具链已升级，它不是当前源码的验收候选，不能以修改旧包或改摘要的方式让门禁通过。

生产使用已确认的真实 HTTPS 宿主和新的不可变版本，移除 `--local` 再生成候选，此时复用原静态渲染器输出 `nginx.conf`。示例域名 `platform.example.com` 仅表示待替换参数，不是本次已确认的部署地址。

构建自动运行 `release:check`，CI 也显式检查实际 `dist/`。门禁验证 HTML、UMD、CSS、固定 SDK 2.0.0、版本/公开配置、当前源码摘要、资源清单和逐文件 SHA-256，并在禁用网络的 VM 中核验四个生命周期与 qiankun 最后全局导出；拒绝旧 ESM/iframe/SDK 1、缺失或多余资源、变更文件和陈旧源码记录。已有旧 `dist/` 未被候选工具覆盖，缺少新清单的旧产物会被门禁拒绝；不能为通过检查改旧包字节或把旧包重新命名为新版本。

### 运行配置与 qiankun 来源

将 `backend/compose.env.example` 复制到源码之外的私有文件，例如 `/srv/saas/private/work-orders.env`，填写：

| 配置 | 用途 |
| --- | --- |
| `POSTGRES_IMAGE` | 已批准的 PostgreSQL 镜像摘要 |
| `WORK_ORDERS_API_IMAGE` / `WORK_ORDERS_FRONTEND_IMAGE` | 上一步构建并发布的镜像摘要 |
| `WORK_ORDERS_POSTGRES_PASSWORD` | 工单独立数据库口令 |
| `WORK_ORDERS_DATABASE_URL` | `postgresql://work_orders:<URL编码密码>@work-orders-postgres:5432/work_orders` |
| `WORK_ORDERS_ALLOWED_ORIGINS` | 平台页面的准确 HTTPS origin，多个用逗号分隔 |
| `PLATFORM_API_ORIGIN` | API 可访问的私有平台 HTTPS origin（资源 authorize 和私有目录必须同源可达） |
| `PLATFORM_CLIENT_ID` / `PLATFORM_CLIENT_SECRET` | 已绑定 work-orders 的独立 APP_RESOURCE 服务凭据，不能使用 OAuth RP secret |
| `PLATFORM_IDENTITY_ISSUER` | 外部凭据的准确 canonical HTTPS issuer，与私有平台 origin 独立 |
| `PLATFORM_RESOURCE_SCOPE_BINDINGS` | 与平台审核记录一致的 JSON 操作→单个 OAuth scope 映射；缺失操作拒绝外部凭据 |
| `EDGE_NETWORK_NAME` | 预先创建、可与平台网关通信的受控网络 |
| `WORK_ORDERS_METRICS_TOKEN` | 可选的独立私有指标 token |

Compose 显式要求 `WORK_ORDERS_ALLOWED_ORIGINS`，缺失/空值在配置展开阶段报错。Rust 启动与前端构建配置均拒绝缺失、空值、`null`、通配符、带路径或尾斜杠的来源；生产只接受 HTTPS，开发可使用准确回环 HTTP。该值来自平台页面地址，不能从私有 `PLATFORM_API_ORIGIN` 猜测。平台同域 API 代理若继续转发浏览器 `Origin`，API 仍执行相同检查。允许来源只负责 CORS，受保护请求仍要求应用 token 与实时授权。

授权预算、自定义 CA、数据库预算等配置若未在基础 Compose 中透传，须一并添加到 override；证书文件还需只读挂载。`PLATFORM_CA_CERT_FILE` 使用容器路径，不能仅设置宿主变量。`PLATFORM_API_ORIGIN` 不能用容器 `localhost` 指代宿主平台。数据库 TLS 根据实际网络要求显式配置，Rust 生产开关不会强制数据库 TLS。

### 启动与健康检查

首次启动 API 前，环境 owner 须使用同版本独立 `work-orders-migrate` 和 owner 连接在专属空库建立当前 `0001` 基线，再向独立受限 LOGIN 运行账号交接 CONNECT、schema USAGE、业务 DML 和核验 SELECT/EXECUTE；不给予 DDL、owner membership 或迁移历史写权限。迁移作业单独执行，不依赖 API/Compose 自动建表；本机 NOLOGIN owner 委托方式见[独立迁移命令](../README.md)。正常 API 只读核验基线，空库、缺少历史、checksum 或结构指纹不匹配均拒绝启动。

下面命令在服务器的 `backend/` 执行，使用同一私有 env 文件；额外配置若使用 override，应每次传入相同的 `-f` 参数：

```sh
docker compose --env-file /srv/saas/private/work-orders.env -f compose.yml config --quiet
docker compose --env-file /srv/saas/private/work-orders.env -f compose.yml up -d
docker compose --env-file /srv/saas/private/work-orders.env -f compose.yml ps
docker compose --env-file /srv/saas/private/work-orders.env -f compose.yml logs --tail 100 work-orders-api
```

服务名为 `work-orders-postgres`、`work-orders-api`、`work-orders-web`。数据库只在内部数据库网络，业务持久数据放 `business-data` 卷。API 与静态前端加入已有 edge 网络，默认只向主机回环暴露 3004 与 3013。API 健康检查访问 `/work-orders-api/health/ready`；静态服务访问 `/healthz`。存活或就绪为成功不代表普通用户业务授权已通过。

API 默认没有开放指标；设置私有 token 后，通过 `/work-orders-api/internal/metrics` 的独立 Bearer token 读取。指标路由由网关/私网控制访问，不用业务应用令牌替代指标凭据。API 日志输出结构化请求信息，可用响应的 `X-Request-Id` 关联排查。

### 网关、静态版本与应用登记

平台网关的工单 API 上游指向 `work-orders-api:3004`，静态上游指向 `work-orders-web:8080`，并按网关自身规则加入允许服务清单。公开静态 URL 应带固定版本，例如 `/micro-static/work-orders/1.0.0/index.html`；网关移除版本路由前缀后再转发到该静态镜像的根目录。登记 `HTML` / `TRUSTED` 入口为最终可访问 URL，应用 basePath 仍为 `/micro/work-orders`。

完整发布 HTML、UMD、CSS、许可证和构建元数据。资源均相对 HTML 入口解析，单个版本中的文件必须来自同一份 `dist/`。缺失资源返回 404，不使用 SPA 回退；HTML 使用 `no-cache`，成功的版本资源使用 immutable 缓存，错误响应使用 `no-store`。

生成的静态 nginx 配置对公开资源提供 `Access-Control-Allow-Origin: *` 且不启用 credentials，供 qiankun fetch HTML/脚本。这里的公开静态资源 CORS 与 API 精确来源授权是两个边界。宿主页面的 CSP 还需允许实际静态入口和业务 API；静态响应的 CSP 不能替宿主完成这一配置。业务 API 路径相对平台 origin 解释时，平台需要提供 `/work-orders-api` 代理。

新版本不能覆盖旧版本 URL。需要回退时为旧版本保留独立静态服务或版本存储，确保 `1.0.0` 地址不会随新镜像变化。发布前核对 `build-info.json` 中的应用、版本、`runtime: qiankun`、`contractVersion: 2.0`、SDK 版本及源码摘要。

### 发布验收与恢复

先验证真实 HTTPS 入口、HTML/JS/CSS MIME、静态跨域读取、资源 404 和 API 预检，再用普通用户验证全部业务动作、深层路由、切组织、撤权、令牌更新和卸载。按照 [API 契约](../API.md)验证并发冲突、未知创建/修改/删除和提醒恢复；单元测试及容器健康状态不能替代平台联调。

升级前备份专属数据库并记录迁移历史、当前镜像摘要、网关版本路由、私有配置版本和未确认写入事件。启动会拒绝不一致的 schema 或迁移 checksum，不要修改已执行 SQL、删除幂等回执/提醒意图或倒退迁移历史以启动旧镜像。

前端回退依靠保留的静态版本和平台入口切换；后端回退要求旧二进制兼容当前数据库。数据库恢复先进入隔离新库，验证租户边界、业务记录和恢复事件后再切流，不删除生产数据卷作为升级步骤。平台统一恢复工具的材料格式与协调流程需要单独对齐，本仓库 Compose 没有自动提供跨服务恢复事务。
