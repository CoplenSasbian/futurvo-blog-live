import fs from 'node:fs';
import path from 'node:path';
import { createMarkdownProcessor } from '@astrojs/markdown-remark';

const EDITOR_HTML = new URL('./editor.html', import.meta.url);
const MAX_BODY_BYTES = 5 * 1024 * 1024;
let markdownProcessorPromise = null;

function remarkDisableHtml() {
  return (tree) => {
    const visit = (node) => {
      if (!node || typeof node !== 'object' || !Array.isArray(node.children)) return;
      for (let index = 0; index < node.children.length; index += 1) {
        const child = node.children[index];
        if (child && child.type === 'html' && typeof child.value === 'string') {
          node.children[index] = { type: 'text', value: child.value };
        } else {
          visit(child);
        }
      }
    };
    visit(tree);
  };
}

function getMarkdownProcessor() {
  if (!markdownProcessorPromise) {
    markdownProcessorPromise = createMarkdownProcessor({
      remarkPlugins: [remarkDisableHtml],
      shikiConfig: { theme: 'github-dark' },
    });
  }
  return markdownProcessorPromise;
}

function stripFrontmatter(text) {
  return text.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/, '');
}

function sendJson(res, status, data) {
  res.statusCode = status;
  res.setHeader('Content-Type', 'application/json; charset=utf-8');
  res.setHeader('Cache-Control', 'no-store');
  res.end(JSON.stringify(data));
}

function readBody(req) {
  return new Promise((resolve, reject) => {
    let body = '';
    req.setEncoding('utf8');
    req.on('data', (chunk) => {
      body += chunk;
      if (Buffer.byteLength(body, 'utf8') > MAX_BODY_BYTES) {
        reject(new Error('内容过大'));
        req.destroy();
      }
    });
    req.on('end', () => resolve(body));
    req.on('error', reject);
  });
}

function unquote(value) {
  const trimmed = value.trim();
  if ((trimmed.startsWith('"') && trimmed.endsWith('"')) || (trimmed.startsWith("'") && trimmed.endsWith("'"))) {
    return trimmed.slice(1, -1);
  }
  return trimmed;
}

function parseFrontmatter(text) {
  const match = text.match(/^---\r?\n([\s\S]*?)\r?\n---/);
  if (!match) return {};
  const fm = match[1];
  const title = unquote((fm.match(/^title:\s*(.*)$/m) || [])[1] || '');
  const date = unquote((fm.match(/^date:\s*(.*)$/m) || [])[1] || '');
  const tags = [];
  const inline = fm.match(/^tags:\s*\[(.*)\]\s*$/m);
  if (inline) {
    for (const part of inline[1].split(',')) {
      const tag = unquote(part);
      if (tag) tags.push(tag);
    }
  } else {
    const block = fm.match(/^tags:\s*\n((?:\s*-\s*.*\n?)+)/m);
    if (block) {
      for (const line of block[1].split(/\r?\n/)) {
        const tag = unquote(line.replace(/^\s*-\s*/, ''));
        if (tag) tags.push(tag);
      }
    }
  }
  return { title, date, tags };
}

function listPosts(contentDir) {
  const items = [];
  for (const folder of ['posts', 'drafts']) {
    const dir = path.join(contentDir, folder);
    if (!fs.existsSync(dir)) continue;
    for (const name of fs.readdirSync(dir)) {
      if (!name.endsWith('.md')) continue;
      const full = path.join(dir, name);
      const stat = fs.statSync(full);
      if (!stat.isFile()) continue;
      const text = fs.readFileSync(full, 'utf8');
      const meta = parseFrontmatter(text);
      items.push({
        file: `${folder}/${name}`,
        slug: name.replace(/\.md$/, ''),
        title: meta.title || name.replace(/\.md$/, ''),
        date: meta.date || '',
        tags: meta.tags || [],
        draft: folder === 'drafts',
        size: stat.size,
        mtimeMs: stat.mtimeMs,
      });
    }
  }
  return items.sort((a, b) => {
    if (a.draft !== b.draft) return a.draft ? 1 : -1;
    return b.date.localeCompare(a.date) || a.slug.localeCompare(b.slug);
  });
}

function resolvePostFile(contentDir, file) {
  if (typeof file !== 'string') throw new Error('缺少文件路径');
  const normalized = file.replace(/\\/g, '/');
  if (!/^(posts|drafts)\/[a-z0-9]+(?:-[a-z0-9]+)*\.md$/.test(normalized)) {
    throw new Error('只允许编辑 content/posts 或 content/drafts 下的合法 Markdown 文件');
  }
  const full = path.resolve(contentDir, normalized);
  const base = path.resolve(contentDir) + path.sep;
  if (!full.startsWith(base)) throw new Error('文件路径越界');
  return full;
}

export function localEditorMiddleware(contentDir) {
  return async (req, res, next) => {
    const url = new URL(req.url || '/', 'http://localhost');
    try {
      if (url.pathname === '/editor' || url.pathname === '/editor/') {
        res.statusCode = 200;
        res.setHeader('Content-Type', 'text/html; charset=utf-8');
        res.setHeader('Cache-Control', 'no-store');
        res.end(fs.readFileSync(EDITOR_HTML, 'utf8'));
        return;
      }
      if (url.pathname === '/__editor/api/posts' && req.method === 'GET') {
        sendJson(res, 200, { posts: listPosts(contentDir) });
        return;
      }
      if (url.pathname === '/__editor/api/post' && req.method === 'GET') {
        const full = resolvePostFile(contentDir, url.searchParams.get('file'));
        if (!fs.existsSync(full)) {
          sendJson(res, 404, { error: '文件不存在' });
          return;
        }
        const stat = fs.statSync(full);
        sendJson(res, 200, { file: url.searchParams.get('file'), content: fs.readFileSync(full, 'utf8'), mtimeMs: stat.mtimeMs });
        return;
      }
      if (url.pathname === '/__editor/api/preview' && req.method === 'POST') {
        const raw = await readBody(req);
        const payload = JSON.parse(raw);
        if (typeof payload.content !== 'string') {
          sendJson(res, 400, { error: 'content 必须是字符串' });
          return;
        }
        const processor = await getMarkdownProcessor();
        const rendered = await processor.render(stripFrontmatter(payload.content));
        sendJson(res, 200, { html: rendered.code });
        return;
      }
      if (url.pathname === '/__editor/api/new' && req.method === 'POST') {
        const raw = await readBody(req);
        const payload = JSON.parse(raw);
        const slug = typeof payload.slug === 'string' ? payload.slug.trim() : '';
        const title = typeof payload.title === 'string' ? payload.title.trim() : '';
        if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(slug) || slug.length > 80) {
          sendJson(res, 400, { error: 'slug 只能用小写字母、数字和连字符，长度 1–80' });
          return;
        }
        if (!title) {
          sendJson(res, 400, { error: '标题不能为空' });
          return;
        }
        const postsFile = path.resolve(contentDir, 'posts', `${slug}.md`);
        const draftsFile = path.resolve(contentDir, 'drafts', `${slug}.md`);
        if (fs.existsSync(postsFile) || fs.existsSync(draftsFile)) {
          sendJson(res, 409, { error: '同名文章已存在' });
          return;
        }
        const now = new Date();
        const pad = (value) => String(value).padStart(2, '0');
        const offset = -now.getTimezoneOffset();
        const sign = offset >= 0 ? '+' : '-';
        const abs = Math.abs(offset);
        const date = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}T${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}${sign}${pad(Math.floor(abs / 60))}:${pad(abs % 60)}`;
        const content = `---\ntitle: ${JSON.stringify(title)}\ndate: ${date}\nsummary: ""\ntags: []\nrecommend: 0\n---\n\n`;
        fs.mkdirSync(path.dirname(draftsFile), { recursive: true });
        fs.writeFileSync(draftsFile, content, 'utf8');
        sendJson(res, 200, { ok: true, file: `drafts/${slug}.md` });
        return;
      }
      if (url.pathname === '/__editor/api/move' && req.method === 'POST') {
        const raw = await readBody(req);
        const payload = JSON.parse(raw);
        const source = resolvePostFile(contentDir, payload.file);
        const targetFolder = payload.to === 'posts' ? 'posts' : payload.to === 'drafts' ? 'drafts' : '';
        if (!targetFolder) {
          sendJson(res, 400, { error: 'to 只能是 posts 或 drafts' });
          return;
        }
        const name = path.basename(source);
        const target = path.resolve(contentDir, targetFolder, name);
        if (source === target) {
          sendJson(res, 200, { ok: true, file: `${targetFolder}/${name}` });
          return;
        }
        if (!fs.existsSync(source)) {
          sendJson(res, 404, { error: '源文件不存在' });
          return;
        }
        if (fs.existsSync(target)) {
          sendJson(res, 409, { error: '目标目录已有同名文件' });
          return;
        }
        fs.mkdirSync(path.dirname(target), { recursive: true });
        fs.renameSync(source, target);
        sendJson(res, 200, { ok: true, file: `${targetFolder}/${name}` });
        return;
      }
      if (url.pathname === '/__editor/api/image' && req.method === 'POST') {
        const raw = await readBody(req);
        const payload = JSON.parse(raw);
        const full = resolvePostFile(contentDir, payload.file);
        const slug = path.basename(full, '.md');
        const match = typeof payload.dataUrl === 'string' ? payload.dataUrl.match(/^data:image\/(png|jpeg|jpg|webp|gif);base64,(.+)$/) : null;
        if (!match) {
          sendJson(res, 400, { error: '只支持粘贴 PNG / JPEG / WebP / GIF 图片' });
          return;
        }
        const ext = match[1] === 'jpeg' ? 'jpg' : match[1];
        const buffer = Buffer.from(match[2], 'base64');
        if (buffer.length === 0 || buffer.length > 20 * 1024 * 1024) {
          sendJson(res, 400, { error: '图片为空或超过 20MB' });
          return;
        }
        const imagesDir = path.resolve(contentDir, 'images', slug);
        fs.mkdirSync(imagesDir, { recursive: true });
        const stamp = new Date().toISOString().replace(/[-:T]/g, '').slice(0, 14);
        const filename = `paste-${stamp}-${Math.random().toString(36).slice(2, 8)}.${ext}`;
        fs.writeFileSync(path.join(imagesDir, filename), buffer);
        sendJson(res, 200, { ok: true, url: `/images/${slug}/${filename}`, filename });
        return;
      }
      if (url.pathname === '/__editor/api/post' && req.method === 'PUT') {
        const raw = await readBody(req);
        const payload = JSON.parse(raw);
        const full = resolvePostFile(contentDir, payload.file);
        if (typeof payload.content !== 'string') {
          sendJson(res, 400, { error: 'content 必须是字符串' });
          return;
        }
        if (!fs.existsSync(full)) {
          sendJson(res, 404, { error: '文件不存在' });
          return;
        }
        fs.writeFileSync(full, payload.content, 'utf8');
        sendJson(res, 200, { ok: true, mtimeMs: fs.statSync(full).mtimeMs });
        return;
      }
      next();
    } catch (error) {
      sendJson(res, 400, { error: error instanceof Error ? error.message : String(error) });
    }
  };
}
