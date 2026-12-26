---
title: "用 GitHub Pages 和 Cloudflare 部署蜉蝣博客，发布第一篇文章"
date: 2026-12-25T21:00:00+08:00
summary: "GitHub Pages 发布文章和 RSS，Cloudflare Worker 处理阅读量、短链和后台。用一个子域名配置两条路由，从本地预览到上线逐项验证。"
tags: ["部署", "教程"]
recommend: 52
cover: "/images/deploy-guide/cover.svg"
pinned: false
---

我想要的是这样一个博客：平时在本地写 Markdown，推到 GitHub 就能发布。读者打开文章时，即使统计服务暂时不可用，照样能读完正文。为此，蜉蝣把展示文章和记录访问分给了两个服务。

下面用 `blog.example.com` 做例子。读者只会看到一个域名，同一个页面发出的请求却分为三类：

| 读者做什么 | 请求示例 | 谁负责 |
| --- | --- | --- |
| 打开文章、看图片、订阅更新 | `/page/…html`、`/images/…`、`/rss.xml` | GitHub Pages 返回 Astro 预先生成的文件 |
| 查看阅读量或热门排行 | `/api/v1/…` | Cloudflare Worker 读写 D1 数据库 |
| 点击短链 | `/go/example-link` | 同一个 Worker 显示目标地址，确认后跳转并计数 |

**只改文章不需要重新部署 Worker。** 反过来，修改后台短链也不用重新生成所有文章。后面遇到问题，先看出错的是哪一种地址。

完整部署需要 GitHub 和 Cloudflare 账号、一个已交给 Cloudflare 管理 DNS 的域名，以及 Git、Node.js 和 npm。模板的工作流用 Node.js 22，当前锁定的 Astro 要求至少 22.22.0；本地选满足版本要求的 Node.js 22 LTS。预留约 15–20 分钟配置，DNS 生效和证书签发可能另需时间。以下命令按 Bash 编写，把示例域名和用户名换成自己的。

## 1. Fork 模板，启用 GitHub Pages

打开 [蜉蝣模板仓库](https://github.com/CoplenSasbian/futurvo-blog)，点右上角的 **Fork**，保留仓库名 `futurvo-blog`。

![GitHub 上 Fork 模板仓库](/images/deploy-guide/step-01-fork.png)

进入自己的仓库，在 **Actions** 页确认启用工作流。再到 **Settings → Pages → Build and deployment**，把 **Source** 设为 **GitHub Actions**。模板已经有发布流程，不用再建一个。

![在 Actions 页面启用工作流](/images/deploy-guide/step-02-enable-actions.png)

把仓库拉到本地。先替换下面的 `<your-github-username>`，再复制命令，避免终端把尖括号当成重定向：

```bash
git clone https://github.com/<your-github-username>/futurvo-blog.git
cd futurvo-blog
npm ci
```

## 2. 设置域名、站名和订阅地址

先在 **Settings → Pages → Custom domain** 填入 `blog.example.com` 并保存，再去配置 DNS。按 [GitHub 的自定义域名说明](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site)，用自定义 Actions 发布时，仓库里的 `CNAME` 文件不能代替这一步。

在本地再改两处。`site/public/CNAME` 只写一行 `blog.example.com`，不带协议和路径。`site/content/site.json` 填写站点资料，这里的 `url` 要带协议：

```json
{
  "title": "小林的开发手记",
  "description": "记录做项目时遇到的问题和解决过程",
  "author": "小林",
  "url": "https://blog.example.com"
}
```

这两处只改一处，可能出现首页能打开，订阅链接却还指向原站的情况。当前模板构建 HTML 和 RSS 时直接读取 `site/content/site.json`。以后改站名也要提交这个文件并重新构建。关于页和页脚分别在 `site/content/about.md` 和 `site/content/footer.md`，发布前一起换成自己的内容。

## 3. 创建 D1 和 KV，配置 Worker

在仓库根目录执行以下命令。D1 存阅读量和短链等数据，KV 用来保存后台会话等运行时数据。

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

## 4. 在本地预览第一篇文章

先在 `content/drafts/` 下新建 `first-post.md`。模板也提供了 `content/posts/welcome.md` 作为例子。下面这几行就能构成一篇完整文章：

```markdown
---
title: "第一篇开发手记"
date: 2026-12-25T21:00:00+08:00
summary: "记录博客第一次部署时验证过的三个地址。"
tags: ["部署"]
---

今天把文章、阅读统计和短链分别跑通了。
```

文件名用小写英文字母、数字和单个连字符，扩展名前不超过 80 个字符。`date` 要带时区。文章地址根据文件名生成，**发布后改标题不影响旧链接，改文件名会改变地址**。

配图放在 `content/images/first-post/`。比如放了一张 `home.png`，正文中图片地址就填 `/images/first-post/home.png`。本教程第一张截图的地址是 `/images/deploy-guide/step-01-fork.png`。站内归档页可以直接写 `/archive.html`。图片文件必须存在，否则构建检查会报错。

```bash
npm run dev
```

打开 `http://localhost:4321`。开发脚本会迁移本地 D1，把 `/api` 和 `/go` 转发到 `http://127.0.0.1:8787`。只试本地预览时，`database_id` 可以先填格式合法的 UUID 占位，线上操作前一定要换成真实 ID。

本地预览能看到草稿，正式站点不会列出草稿。**公开仓库里的草稿源码仍然公开**，图片目录也会整体复制到站点。私密材料别提交。确认可以发布后，按 `Ctrl+C` 停止预览，把文章移到 `content/posts/first-post.md`，不要在两个目录保留同名副本。

## 5. 迁移数据库，发布 Worker

`--local` 只建本地表，线上还要执行 `--remote`。部署后按提示设置后台口令 `ADMIN_TOKEN`，不要把口令写进仓库。

```bash
cd worker
npx wrangler d1 migrations apply futurvo-blog-views-db --local
npx wrangler d1 migrations apply futurvo-blog-views-db --remote
cd ..
npm run worker:deploy

# 按提示输入后台管理口令
cd worker
npx wrangler secret put ADMIN_TOKEN
cd ..
```

![Wrangler 部署 Worker 成功](/images/deploy-guide/step-04-worker-deploy.png)

## 6. 配置 DNS，推送静态站点

在 Cloudflare 打开 `example.com`，进入 **DNS → Records → Add record**。添加一条 `CNAME`，名称填 `blog`，目标填 `<your-github-username>.github.io`，不带仓库名。TTL 选 `Auto`。

![Cloudflare DNS 添加 CNAME 记录](/images/deploy-guide/step-05-dns.png)

首次绑定时，可以先用 **DNS only**，等 GitHub Pages 完成域名检查并签发证书，再切到 **Proxied**（橙色云）。[Worker 路由要求请求经过 Cloudflare](https://developers.cloudflare.com/workers/configuration/routing/routes/)。如果一直保持灰色云，文章能看，统计和短链却用不了。源站证书生效后，建议使用 [Full (strict)](https://developers.cloudflare.com/ssl/origin-configuration/ssl-modes/full-strict/)。

回到仓库根目录，确认没有把口令或其他无关文件放进提交，再推送。下面只暂存站点配置和第一篇文章；图片、关于页和页脚有改动时也要加入暂存区：

```bash
npm test
npm run build
git status --short
git add site/public/CNAME site/content/site.json content/posts/first-post.md
# 把实际修改的其他文件和配置逐个加入暂存区，确认没有口令或私密文件
git diff --cached --stat
git commit -m "Configure my blog"
git push origin main
```

![GitHub Actions 中 CI 与 Deploy Pages 都成功](/images/deploy-guide/step-06-actions.png)

在 **Actions** 页看 `CI` 和 `Deploy Pages` 的结果。前者跑检查和测试，后者发布静态站点。以后推文章到 `main` 就会自动发布，改了 Worker 代码则要另跑 `npm run worker:deploy`。

## 7. 分别验证文章、RSS、统计和短链

在首页打开第一篇文章，检查正文和图片。再访问 `https://blog.example.com/rss.xml`，核对频道标题、文章链接和正式域名。如果频道标题或链接还是模板里的内容，先查仓库里的站点资料，不要反复部署 Worker。

![部署完成后的博客首页](/images/deploy-guide/step-07-live.png)

再用两条命令分别检查 Worker 和短链：

```bash
curl https://blog.example.com/api/v1/health
# {"ok":true,"service":"futurvo-blog-views","version":"1"}

curl -sS -D - -o /dev/null https://blog.example.com/go/example-link
# HTTP/2 200
```

第一条返回 `ok: true`，说明 Worker 可以对 D1 执行一次简单查询，不能证明阅读量表已经建好。再点进文章，看阅读量能否显示。第二条用 GET 请求短链提示页，预期返回 `200`。不要用 `curl -I`，它发的是 HEAD 请求。用浏览器打开 `/go/example-link`，点「继续访问」才会跳转并计数。

打开 `https://blog.example.com/admin.html`，用第 5 步设置的 `ADMIN_TOKEN` 登录。会话有效期为 8 小时。「短链映射」里可以调整跳转地址；「热度管理」可以改展示值，真实阅读量只读。访客统计和操作日志包含 IP 等信息，公开分享后台截图前记得遮挡。

Worker 还保留了 `/api/v1/site` 和 `/api/v1/admin/site` 两个接口。它们读写的是 KV 数据，不能代替当前模板构建时读取的 `site/content/site.json`。修改仓库配置后，推到 `main` 即可重建，也可在 **Actions → Deploy Pages → Run workflow** 里手动触发。

## 部署后排错

| 现象 | 先查哪里 |
| --- | --- |
| `/api/...` 返回 404 或一整页 HTML | 检查 DNS 是否已代理、Worker 是否部署，以及两条路由的域名和 `zone_name`。 |
| 403 `ORIGIN_NOT_ALLOWED` | `ALLOWED_ORIGINS` 要与浏览器的协议、域名和端口一致。 |
| 标题或简介还是空的 | 检查 `site/content/site.json` 的格式、字段和最近一次 `Deploy Pages` 用的提交。 |
| `/go/xxx` 返回 404 | 先查后台是否停用了同名短链，再查 `worker/src/links.json`。名称用小写字母、数字和连字符；改文件后要重新部署 Worker。 |
| 推送后看不到文章 | 确认稿件已移出 `content/drafts/`，再看 `Deploy Pages` 是否成功。若是 CDN 缓存，等一两分钟再刷新。 |
