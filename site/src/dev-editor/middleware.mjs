import fs from 'node:fs';
import path from 'node:path';

const EDITOR_HTML = new URL('./editor.html', import.meta.url);
const MAX_BODY_BYTES = 5 * 1024 * 1024;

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
