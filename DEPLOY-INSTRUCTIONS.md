# M4Dash Demo — инструкции по развёртыванию на сервере

## 1. DNS-запись (обязательно)

Добавить A-запись в DNS-зоне `m4proxy.ru`:

```
dash.m4proxy.ru.    A    <IP-АДРЕС-СЕРВЕРА>
```

Без этой записи Certbot не сможет верифицировать домен.

## 2. Копирование файлов на сервер

```bash
# На сервере:
sudo mkdir -p /var/www/dash.m4proxy.ru
sudo mkdir -p /etc/nginx/configs
sudo mkdir -p /etc/letsencrypt/options-ssl-nginx.conf  # уже есть

# Скопировать конфиг Nginx:
sudo cp nginx-dash.m4proxy.ru.conf /etc/nginx/configs/dash.m4proxy.ru.conf

# Скопировать .htpasswd:
sudo cp /tmp/.dash-auth /etc/nginx/.dash-auth
sudo chown root:www-data /etc/nginx/.dash-auth
sudo chmod 640 /etc/nginx/.dash-auth
```

## 3. Проверка и перезапуск Nginx

```bash
sudo nginx -t
sudo systemctl reload nginx
```

## 4. HTTPS (Certbot)

```bash
sudo certbot --nginx -d dash.m4proxy.ru --non-interactive --agree-tos --email admin@m4proxy.ru
```

## 5. Скрипт деплоя

```bash
# На сервере:
sudo cp deploy-demo.sh /var/www/dash.m4proxy.ru/
sudo chown -R user:user /var/www/dash.m4proxy.ru
sudo chmod +x /var/www/dash.m4proxy.ru/deploy-demo.sh

# Запуск:
bash /var/www/dash.m4proxy.ru/deploy-demo.sh
```

## 6. Проверка

```bash
curl -sI https://dash.m4proxy.ru/ | head -5
curl -sI https://dash.m4proxy.ru/layout | head -5
curl -sI https://dash.m4proxy.ru/llm | head -5
curl -sI https://dash.m4proxy.ru/settings | head -5
```

## 7. Данные доступа

- **URL:** https://dash.m4proxy.ru
- **Логин:** m4dash-demo
- **Пароль:** M4Dash-Demo-2026!
- **Демо-режим:** активен по умолчанию (без ?demo=1)

## 8. Безопасность

- HTTP Basic Auth защищает все страницы
- HTML не кешируется (no-cache)
- Статические ресурсы (js/css) кешируются на 1 год
- robots.txt запрещает индексацию
- .well-known доступен только для ACME challenge
- Порт 3000 не проксируется наружу
- Rust API и SSE не доступны извне
