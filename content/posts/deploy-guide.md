---
title: "部署指南：把蜉蝣搬到你自己的域名上"
date: 2026-12-22T20:00:00+08:00
summary: "从 Fork 仓库到正式上线：串起 GitHub Pages、Cloudflare Worker + D1/KV 与同源路由，一刻钟搭好一套动静结合的个人博客。"
tags: ["部署", "教程"]
cover: "/images/deploy-guide/cover.svg"
draft: false
pinned: false
---

> 「蜉蝣」采用一套很省心的混搭架构：静态文章直接托付给 GitHub Pages，阅读计数、热门排行和短链跳转则交给同域名下的 Cloudflare Worker + D1 处理。不用买服务器，也不用操心跨域；手快的话，十五到二十分钟就能全部跑通。

为了方便对照，下文统一拿 `blog.example.com` 当博客访问域名，`example.com` 当托管在 Cloudflare 的主域名，`<your-github-username>` 代表你的 GitHub 账号名。动手时记得替换成你手头的真实信息。

## 动手前先备好

- 一个 GitHub 账号；
- 一个 Cloudflare 账号，并且主域名已经迁入 Cloudflare（NS 记录由 Cloudflare 接管）；
- 本地装好 Node.js 22 LTS 与 npm。

## 第一步：Fork 模板并唤醒 Actions

打开模板仓库主页，点右上角的 **Fork**，先在自己名下复刻一份。

![GitHub 上 Fork 模板仓库](/images/deploy-guide/step-01-fork.png)

*图 1：Fork 一份仓库到自己账号下*

出于安全策略，GitHub 默认会冻结 Fork 仓库里的自动工作流。切到仓库顶部的 **Actions** 标签页，点一下绿色的确认按钮把 workflows 打开。

![在 Actions 页面启用工作流](/images/deploy-guide/step-02-enable-actions.png)

*图 2：手动唤醒 Actions 工作流*

打开之后，往后每次向 `main` 分支推代码，测试与 Pages 部署都会自动跟进。现在把仓库拉到本地装好依赖：

```bash
git clone https://github.com/<your-github-username>/futurvo-blog.git
cd futurvo-blog
npm ci
```

## 第二步：写好自定义域名

打开 `site/public/CNAME`，把里头的内容改成你打算用的博客域名（比如 `blog.example.com`）。至于站名、简介、作者署名这些常规信息，模板没有写死在代码里，而是放在 Cloudflare KV 中——等会儿上线后进后台页面填一遍就行。

顺带一提：写文章插站内链接时，尽量写成 `/archive.html` 这类相对路径，哪天心血来潮换域名也不用翻旧账。前端调统计接口同样默认走同源相对路径，不用填任何 API 地址。

## 第三步：建好 D1 与 KV，发掉 Worker

回到项目根目录，先登录 Cloudflare CLI，接着一口气建好 D1 数据库和 KV 命名空间：

```bash
npx wrangler login
npx wrangler d1 create futurvo-blog-views-db
npx wrangler kv namespace create SITE_KV
```

![终端里创建 D1 数据库](/images/deploy-guide/step-03-d1.png)

*图 3：记下终端回显里的 `database_id`*

把刚才吐出来的 `database_id` 和 KV `id` 抄进 `worker/wrangler.jsonc`，顺手把路由域名、Zone 和允许的来源一并改成你自己的：

```jsonc
{
  "d1_databases": [
    {
      "binding": "DB",
      "database_name": "futurvo-blog-views-db",
      "database_id": "YOUR_D1_DATABASE_ID",
      "migrations_dir": "migrations"
    }
  ],
  "kv_namespaces": [
    { "binding": "SITE_KV", "id": "YOUR_KV_NAMESPACE_ID" }
  ],
  "routes": [
    { "pattern": "blog.example.com/api/*", "zone_name": "example.com" },
    { "pattern": "blog.example.com/go/*", "zone_name": "example.com" }
  ],
  "vars": {
    "ALLOWED_ORIGINS": "https://blog.example.com,http://localhost:4321,http://127.0.0.1:4321"
  }
}
```

改这份配置时有几处特别容易踩坑，多留个心眼：

- **绑定名别乱改**：数据库 `binding` 必须叫 `DB`，KV 必须叫 `SITE_KV`，Worker 代码里是按名字直取的。
- **主域名与子域名分清**：`zone_name` 只填顶层主域名 `example.com`，千万别带上 `blog.`；完整的子域名路径写在 `pattern` 里。
- **只拦接口，别拦整站**：`routes` 只挂 `/api/*` 和 `/go/*` 两条就够了。**不要**给博客域名绑 Worker 自定义域，也别写 `blog.example.com/*`，不然连正常的静态文章页都会被 Worker 截胡。
- **白名单协议要写全**：`ALLOWED_ORIGINS` 用英文逗号隔开，线上域名务必带上 `https://`。

核对无误后，跑完表结构迁移、发布 Worker，再设一把后台登录口令：

```bash
cd worker
npx wrangler d1 migrations apply futurvo-blog-views-db --local
npx wrangler d1 migrations apply futurvo-blog-views-db --remote
cd ..
npm run worker:deploy

# 设置后台管理口令（按提示输入一串高强度密钥，切忌直接写进代码仓库）
cd worker
npx wrangler secret put ADMIN_TOKEN
cd ..
```

![Wrangler 部署 Worker 成功](/images/deploy-guide/step-04-worker-deploy.png)

*图 4：终端打印出 `/api/*` 和 `/go/*` 两条路由即告成功*

## 第四步：去 Cloudflare 配一条 DNS

打开 Cloudflare 控制台，点进主域名 `example.com`，在 **DNS → Records** 里点 **Add record** 添一条解析：

- **类型**：`CNAME`
- **名称**：`blog`
- **目标**：`<your-github-username>.github.io`
- **代理状态**：**Proxied（点亮那朵橙色云）**
- **TTL**：`Auto`

![Cloudflare DNS 添加 CNAME 记录](/images/deploy-guide/step-05-dns.png)

*图 5：指向 GitHub Pages 域名，并务必开启橙色云代理*

注意，那朵**橙色云**必须点亮——要是切成仅 DNS 的灰色云，流量不经过 Cloudflare 边缘节点，刚才绑的 `/api/*` 和 `/go/*` 路由就彻底失效了。其余不匹配这两条前缀的请求，Cloudflare 会老老实实回源到 GitHub Pages 拉静态网页。另外，建议顺手把 SSL/TLS 加密模式设成 **Full (strict)**，免得遇到重定向死循环。

## 第五步：推送代码，验收上线

把刚才改好的 `CNAME` 和 `wrangler.jsonc` 一并提交推送：

```bash
git add -A
git commit -m "Configure my blog"
git push origin main
```

切回 GitHub 仓库的 **Actions** 页面盯着看一眼，等 `CI` 和 `Deploy Pages` 两个任务双双亮绿钩，静态页面就已经在路上了。

![GitHub Actions 中 CI 与 Deploy Pages 都成功](/images/deploy-guide/step-06-actions.png)

*图 6：CI 与 Deploy Pages 全部跑通*

浏览器敲入 `https://blog.example.com`，应该就能见到下面这副清爽的首页了：

![部署完成后的博客首页](/images/deploy-guide/step-07-live.png)

*图 7：新站正式开张*

再开终端敲两条 `curl`，探一探同源 API 和短链跳转通没通：

```bash
curl https://blog.example.com/api/v1/health
# {"ok":true,"service":"futurvo-blog-views","version":"1"}

curl -I https://blog.example.com/go/example-link
# HTTP/2 200
```

只要健康检查正常吐出 JSON，且文章页里的阅读数和侧栏热榜能顺利刷出来，前后端就算彻底握手成功了。

## 第六步：进后台填好站点招牌

浏览器访问 `https://blog.example.com/admin.html`（一个同样托管在 Pages 上的轻量后台），输入第三步设好的 `ADMIN_TOKEN` 登录。Worker 验证通过后会发一枚有效期 8 小时的会话令牌。在表单里填好你的博客标题、一句话简介、作者名和正式网址，点保存——数据落入 KV 后，前台页面调 `GET /api/v1/site` 就能立刻读到。

后台侧边栏还附带了三块日常打理很顺手的小面板：

- **操作日志**：每一次登录尝试、登出和改配置都会记入 D1 的 `admin_logs` 表，连带留存来源 IP、Cloudflare 识别的地区、UA 和变更摘要，方便查账。
- **热度管理**：每篇文章和标签都拆了「真实阅读数」和「展示阅读数」两列——真实列只读，读者每看一次两列同步加一，而前台榜单按展示列排。你可以在这儿搜文章、按标签筛、手动微调展示热度，或者在刚搭站时点一下「随机填充假数据」看看排版效果。
- **访客统计**：看一眼独立访客与总浏览量，底下按分页列出指纹去重后的来访记录（IP、归属地、访问频次及最近看过的页面）。

要是不爱点网页表单，直接拿命令行敲两条请求也能把站点信息灌进去：

```bash
# 1. 拿 ADMIN_TOKEN 换一枚临时会话 token
curl -X POST https://blog.example.com/api/v1/admin/login \
  -H "Content-Type: application/json" \
  -d '{"password":"<ADMIN_TOKEN>"}'
# 返回 {"token":"...","expiresAt":"..."}

# 2. 带着 token 写入站点元数据
curl -X PUT https://blog.example.com/api/v1/admin/site \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{"title":"<站点标题>","description":"<站点描述>","author":"<作者>","url":"https://blog.example.com"}'
```

每次 GitHub Actions 跑构建时，会自动拉一次 `/api/v1/site`，把标题和简介静态烘焙进 HTML、RSS 与 sitemap 里；同时浏览器打开页面时也会动态拉取刷新，所以平时在后台改个签名，保存后直接刷网页就能生效。

## 本地怎么写文章与调试

平时写新稿子或改样式，推上线前可以在本地起一整套联调环境。在项目根目录跑：

```bash
npm run dev
```

脚本会先在本地 SQLite 里跑完 D1 迁移，接着把本地 Worker（`http://127.0.0.1:8787`）和 Astro 开发服（`http://localhost:4321`）一块儿拉起来，自动把 `/api` 与 `/go` 代理过去——跟线上一样走同源请求，完全不用折腾环境变量。写完了按一下 `Ctrl+C`，前后端两个进程会干干净净一并退出。

注意第一次在本地跑之前，`worker/wrangler.jsonc` 里的 `database_id` 也得有值（纯本地玩玩的话，随便填一串合法的 UUID 占位就能跑）。想单跑单元测试或静态构建，分别敲 `npm test` 和 `npm run build` 即可。

## 踩坑速查

| 遇到的状况 | 先查哪里 |
| --- | --- |
| 请求 `/api/...` 报 404，或者吐出一整页 HTML | 看 Worker 发成功没有、Routes 是不是精确绑在 `blog.example.com/api/*` 与 `/go/*`、`zone_name` 有没有误带前缀，以及 DNS 那朵橙色云点亮没；顺手确认没给博客域名绑过 Worker 自定义域 |
| 接口报 403 `ORIGIN_NOT_ALLOWED` | 核对 `ALLOWED_ORIGINS` 里有没有把当前浏览器地址栏的「协议 + 域名 + 端口」一字不差写进去 |
| 网页标题或简介还是空的、没刷新 | 去 `/admin.html` 确认点过保存；刚建站第一次推代码时若 Worker 还没发上去，等配好后重跑一次 Actions 构建即可烘焙进静态页 |
| 访问 `/go/xxx` 短链返回 404 | 翻一下 `worker/src/links.json` 里有没有这个 key、命名符不符合 slug 规范；改完 `links.json` 记得重跑一遍 `npm run worker:deploy` |
| 推了新文章但线上首页没动静 | 点进 GitHub Actions 看 `Deploy Pages` 有没有报错卡住；偶尔 CDN 缓存慢半拍，等一两分钟或手动 Re-run 一次就好 |

## 配图怎么放最清爽

推荐按文章文件名（slug）分目录归置图片，统一丢在 `content/images/<文章 slug>/` 底下。比如这篇教程的截图全躺在 `content/images/deploy-guide/` 里，写 Markdown 时直接写 `/images/deploy-guide/step-01-fork.png` 就能引用——各管各的摊子，文章多了也不怕重名打架。
