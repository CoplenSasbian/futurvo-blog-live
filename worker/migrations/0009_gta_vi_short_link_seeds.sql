-- 本站 GTA VI 指南当前使用的短链初始映射。
-- 后续在 /admin.html「短链映射」修改目标即可，不需要改文章或重跑此迁移。
INSERT OR IGNORE INTO link_mappings (short_key, target_url, created_at, updated_at) VALUES
  ('gta-resource', 'https://pan.xunlei.com/s/VP9XCQdHk-aqQPU30qsJDS9gA1#', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('gta-executable', 'https://pan.xunlei.com/s/VP9XGPWMPlxgIJv3BKgcqxaeA1#', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('vodka-repo', 'https://git.vodka.build/skuza/vodka', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('vodka-releases', 'https://git.vodka.build/skuza/vodka/releases', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('vodka-portable', 'https://pan.xunlei.com/s/VP9XozXB7GcDhGrBsGqYDBZlA1#', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-repo', 'https://git.larpcity.xyz/larpcity/larpcity-neo', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-releases', 'https://git.larpcity.xyz/larpcity/larpcity-neo/releases', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-nvidia', 'https://git.larpcity.xyz/larpcity/larpcity-neo/releases/download/neo-t15/larpcity-neo-t15-windows-nvidia-FULL.zip', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-amd', 'https://git.larpcity.xyz/larpcity/larpcity-neo/releases/download/neo-t15/larpcity-neo-t15-windows-amd-FULL.zip', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-sha256-nvidia', 'https://git.larpcity.xyz/larpcity/larpcity-neo/releases/download/neo-t15/sha256.txt', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-sha256-amd', 'https://git.larpcity.xyz/larpcity/larpcity-neo/releases/download/neo-t15/sha256-amd.txt', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-guide', 'https://git.larpcity.xyz/larpcity/larpcity-neo/releases/download/neo-t15/LarpCity-Neo-Test-15-Guide.pdf', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-launcher-repo', 'https://github.com/CoplenSasbian/LarpNeoLauncher-releases', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-launcher-releases', 'https://github.com/CoplenSasbian/LarpNeoLauncher-releases/releases', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z'),
  ('larpneo-launcher-portable', 'https://pan.xunlei.com/s/VP9XrUZggmYZEwUHj9FcTHeUA1#', '2026-12-23T13:15:00.000Z', '2026-12-23T13:15:00.000Z');
