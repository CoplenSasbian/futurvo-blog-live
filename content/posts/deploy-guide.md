---
title: "用 GitHub Pages 和 Cloudflare 把蜉蝣部署到自己的域名"
date: 2026-12-25T21:00:00+08:00
summary: "从 Fork 模板到发布第一篇文章，分开验证静态页面、阅读统计和短链，再让 RSS 用上自己的站名和域名。"
tags: ["部署", "教程"]
recommend: 52
cover: "/images/deploy-guide/cover.svg"
pinned: false
---

把「蜉蝣」部署到 `blog.example.com`，不用买服务器。GitHub Pages 托管文章，Cloudflare Worker 只处理 `/api/*` 和 `/go/*`。所以，**首页能打开，只能说明静态页面已经发布**。还要试一次阅读统计和短链，才能知道两条路由有没有配对。

先准备 GitHub 和 Cloudflare 账号，把主域名 `example.com` 的 DNS 交给 Cloudflare 管理，本地装好 Git、Node.js 22 LTS 和 npm。配置约需 15–20 分钟，DNS 生效和证书签发可能要另外等。下文的域名和 `<your-github-username>` 都换成你自己的。

## 1. Fork 模板，启用 GitHub Pages

打开 [蜉蝣模板仓库](https://github.com/CoplenSasbian/futurvo-blog)，点右上角的 **Fork**，保留仓库名 `futurvo-blog`。

![GitHub 上 Fork 模板仓库](/images/deploy-guide/step-01-fork.png)

进入自己的仓库，在 **Actions** 页确认启用工作流。再到 **Settings → Pages → Build and deployment**，把 **Source** 设为 **GitHub Actions**。模板已经有发布流程，不用再建一个。

![在 Actions 页面启用工作流](/images/deploy-guide/step-02-enable-actions.png)

把仓库拉到本地，安装依赖：

```bash
git clone https://github.com/<your-github-username>/futurvo-blog.git
cd futurvo-blog
npm ci
```

## 2. 在 GitHub 和仓库里填好域名

先在 **Settings → Pages → Custom domain** 填入 `blog.example.com` 并保存，再去配置 DNS。按 [GitHub 的自定义域名说明](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site)，用自定义 Actions 发布时，仓库里的 `CNAME` 文件不能代替这一步。

本地的 `site/public/CNAME` 也要改，文件里只写一行 `blog.example.com`，不带 `https://`。构建脚本用它确定站点地址，并从这个域名读取站名和简介。

## 3. 创建 D1 和 KV，配置 Worker

在仓库根目录执行以下命令。D1 存阅读量和短链等数据，KV 存站点信息和后台会话。

```bash
npx wrangler login
npx wrangler d1 create futurvo-blog-views-db
npx wrangler kv namespace create SITE_KV
```

![终端里创建 D1 数据库](/images/deploy-guide/step-03-d1.png)

记下 D1 的 `database_id` 和 KV 的 `id`。打开 `worker/wrangler.jsonc`，按下面的示例修改对应字段，保留原有的 `name`、`main` 和 `compatibility_date`。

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

`DB` 和 `SITE_KV` 是代码使用的绑定名，不要改。`zone_name` 填 Cloudflare 管理的主域名，`pattern` 才写完整的博客域名。`ALLOWED_ORIGINS` 要带协议，多个地址用英文逗号分隔。

只给 Worker 配这两条路由。写成 `blog.example.com/*` 或把整个博客域名绑定为 Worker 自定义域，文章请求也会交给 Worker，反而到不了 Pages。

## 4. 迁移数据库，发布 Worker

`--local` 只建本地表，线上还要执行 `--remote`。部署后按提示设置后台口令 `ADMIN_TOKEN`，不要把口令写进仓库。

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

## 5. 配置 DNS，推送静态站点

在 Cloudflare 打开 `example.com`，进入 **DNS → Records → Add record**。添加一条 `CNAME`，名称填 `blog`，目标填 `<your-github-username>.github.io`，不带仓库名。TTL 选 `Auto`。

![Cloudflare DNS 添加 CNAME 记录](/images/deploy-guide/step-05-dns.png)

首次绑定时，可以先用 **DNS only**，等 GitHub Pages 完成域名检查并签发证书，再切到 **Proxied**（橙色云）。[Worker 路由要求请求经过 Cloudflare](https://developers.cloudflare.com/workers/configuration/routing/routes/)。如果一直保持灰色云，文章能看，统计和短链却用不了。源站证书生效后，建议使用 [Full (strict)](https://developers.cloudflare.com/ssl/origin-configuration/ssl-modes/full-strict/)。

回到仓库根目录，确认没有把口令或其他无关文件放进提交，再推送：

```bash
git add -A
git commit -m "Configure my blog"
git push origin main
```

![GitHub Actions 中 CI 与 Deploy Pages 都成功](/images/deploy-guide/step-06-actions.png)

在 **Actions** 页看 `CI` 和 `Deploy Pages` 的结果。前者跑检查和测试，后者发布静态站点。以后推文章到 `main` 就会自动发布，改了 Worker 代码则要另跑 `npm run worker:deploy`。

## 6. 分别检查首页、统计和短链

打开 `https://blog.example.com`，从首页点进一篇文章，看看阅读数能否显示。

![部署完成后的博客首页](/images/deploy-guide/step-07-live.png)

再用两条命令分别检查 Worker 和短链：

```bash
curl https://blog.example.com/api/v1/health
# {"ok":true,"service":"futurvo-blog-views","version":"1"}

curl -sS -D - -o /dev/null https://blog.example.com/go/example-link
# HTTP/2 200
```

第一条返回 `ok: true`，说明 Worker 可以查询 D1。第二条用 GET 请求短链提示页，预期返回 `200`。不要用 `curl -I`，它发的是 HEAD 请求。用浏览器打开 `/go/example-link`，点「继续访问」才会跳转并计数。

## 7. 保存站名，再构建一次 RSS

打开 `https://blog.example.com/admin.html`，用第 4 步设置的 `ADMIN_TOKEN` 登录。会话有效期为 8 小时。填好标题、简介、作者和带 `https://` 的正式网址，保存后打开 `/api/v1/site` 核对。

第一次发布时，KV 里还没有站名。浏览器能重新读取站点信息，已经生成的 HTML、RSS 和站点地图却不会跟着改。去 **Actions → Deploy Pages → Run workflow**，选 `main` 再构建一次。打开 `/rss.xml`，检查文章链接是否指向自己的域名。

如果想用命令行设置，同样先登录，再用返回的临时令牌保存：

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

后台的「短链映射」可以直接改跳转地址，不必重新部署。「热度管理」能改展示值，真实阅读量只读。排查访问问题时可以看「访客统计」和「操作日志」，两处都会记录 IP 等信息。

## 写第一篇文章

照着 `content/posts/welcome.md` 新建一篇 Markdown。还不想发布就放在 `content/drafts/`，写好后移到 `content/posts/`。图片按文件名分目录，例如这篇教程的图片放在 `content/images/deploy-guide/`，正文里写 `/images/deploy-guide/step-01-fork.png`。站内链接也可以直接写 `/archive.html`。

在仓库根目录启动预览：

```bash
npm run dev
```

打开 `http://localhost:4321`。脚本会迁移本地 D1，并把 `/api` 和 `/go` 转发到 `http://127.0.0.1:8787`。只在本地试用时，`database_id` 也要填，可以先用合法的 UUID 占位。按 `Ctrl+C` 停止预览。推送前可用 `npm test` 和 `npm run build` 分别检查测试和构建。

## 部署后排错

| 现象 | 先查哪里 |
| --- | --- |
| `/api/...` 返回 404 或一整页 HTML | 检查 DNS 是否已代理、Worker 是否部署，以及两条路由的域名和 `zone_name`。 |
| 403 `ORIGIN_NOT_ALLOWED` | `ALLOWED_ORIGINS` 要与浏览器的协议、域名和端口一致。 |
| 标题或简介还是空的 | 先看 `/api/v1/site`。有数据就重跑 `Deploy Pages`，没有就回后台检查保存结果。 |
| `/go/xxx` 返回 404 | 先查后台是否停用了同名短链，再查 `worker/src/links.json`。名称用小写字母、数字和连字符；改文件后要重新部署 Worker。 |
| 推送后看不到文章 | 确认稿件已移出 `content/drafts/`，再看 `Deploy Pages` 是否成功。若是 CDN 缓存，等一两分钟再刷新。 |
