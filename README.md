# 工单管理微应用

工单业务由 Vue 3 前端、Rust API 和独立 PostgreSQL 数据库组成。前端运行在平台的 qiankun 宿主中，平台提供应用令牌、用户与组织上下文、导航和 CSV 下载服务；API 按请求向平台核验身份与授权，再访问自己的业务库。

当前前端发布链路采用 qiankun HTML 入口、classic UMD 生命周期与固定 SDK 3.0.0。Rust 配置和 Compose 均要求显式填写准确的平台页面来源，拒绝 `null`、通配符和缺失配置；业务请求仍逐次校验应用令牌与授权。构建会验证实际 UMD、SDK、资源与摘要，并可生成只新增、不覆盖旧版本的静态候选包，步骤见[部署指南](backend/docs/development.md#构建部署与恢复)。

当前本地验收候选是 `frontend/deploy/micro-apps/work-orders/versions/2.0.1-qiankun/`，使用 `http://127.0.0.1:3000` 宿主和 `/work-orders-api`。它是尚未部署的本机候选；旧 `2.0.0-qiankun` 保留原字节。复核当前候选使用 `release:check`，生成后续候选必须选择未使用的新版本，不能覆盖已有目录。

| 阅读目的 | 文档 |
| --- | --- |
| 准备平台、数据库并在本地启动 | [开发指南](backend/docs/development.md) |
| 接入 qiankun、构建前端和理解生命周期 | [前端说明](frontend/README.md) |
| 运行 Rust 服务并理解配置与迁移 | [后端说明](backend/README.md) |
| 调用接口、处理授权与未知写入结果 | [API 契约](backend/API.md) |
| 镜像、静态版本、网关和回退 | [部署指南](backend/docs/development.md#构建部署与恢复) |

目录 `frontend/` 与 `backend/` 分别是独立构建上下文，不需要读取相邻平台或 SDK 源码仓库。`backend/manifests/` 提供应用登记与授权示例，`backend/migrations/` 保存业务库的不可变迁移。SDK、共享指标库与部署助手的固定摘要由 `backend/dependencies.lock.json` 记录。

开发工具版本为 Node.js 24.22.1、npm 11.16.0、Rust 1.97.0。前端默认端口 3013，API 默认端口 3004，平台访问路由为 `/micro/work-orders`，业务 API 前缀为 `/work-orders-api`。平台、机密客户端、功能权限与组织范围需要事先准备，直接打开微应用静态入口不会生成登录身份。

后端仅保留 Rust 运行与测试入口；旧 Node 服务、双迁移历史和兼容测试已移除。在 backend 执行 cargo test --locked --all-targets，数据库测试使用明确的任务自有 PostgreSQL。

## 系统基线

本仓库按全新系统维护，业务数据库使用当前 `0001` 初始化基线，不兼容旧迁移链或旧业务数据；软件版本以组件 manifest 和固定交付材料为准。平台登录使用 SSO/OIDC BFF，历史验收结果不能代表当前版本通过。
