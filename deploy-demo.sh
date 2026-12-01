#!/usr/bin/env bash
# deploy-demo.sh — статическая сборка Nuxt 4 и атомарное обновление демо-версии
# Вызывать: bash deploy-demo.sh
set -euo pipefail

DEPLOY_DIR="/var/www/dash.m4proxy.ru"
STAGING_DIR="${DEPLOY_DIR}.staging"
BACKUP_DIR="${DEPLOY_DIR}.backup.$(date +%Y%m%d%H%M%S)"

cd "$(dirname "$0")/frontend"

# 1. Статическая сборка
echo "→ npm run generate..."
npm run generate || { echo "❌ Сборка не удалась"; exit 1; }

# 2. Атомарное обновление: staging → deploy
echo "→ Подготовка staging..."
rm -rf "$STAGING_DIR"
cp -r .output/public "$STAGING_DIR"

# 3. Демо-режим по умолчанию: модифицируем index.html
echo "→ Активация demo-режима по умолчанию..."
sed -i 's|<div id="__nuxt"></div>|<div id="__nuxt"></div>\n<script>window.__NUXT__=window.__NUXT__||{};window.__NUXT__.demo=true;</script>|' "$STAGING_DIR/index.html"

# 4. Атомарная замена
echo "→ Атомарная замена..."
if [ -d "$DEPLOY_DIR" ]; then
    mv "$DEPLOY_DIR" "$BACKUP_DIR"
fi
mv "$STAGING_DIR" "$DEPLOY_DIR"

# 5. Очистка старых бэкапов (оставляем последние 5)
ls -dt "${DEPLOY_DIR}.backup."* 2>/dev/null | tail -n +6 | xargs -r rm -rf

echo "✅ Демо-версия обновлена: $DEPLOY_DIR"
echo "   Проверка: curl -sI https://dash.m4proxy.ru/ | head -5"
