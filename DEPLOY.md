# 🚀 Deploy на Shuttle - Инструкция

## Шаг 1: Получи API Key

1. Зайди на https://console.shuttle.dev
2. Зарегистрируйся / войди
3. Получи API ключ в настройках

## Шаг 2: Авторизуйся

```bash
cargo shuttle login --api-key <твой-ключ>
```

Или:
```bash
cargo shuttle login
# Введи API key когда попросит
```

## Шаг 3: Инициализируй проект (опционально)

```bash
cargo shuttle project create
# Название: ai-recipe-engine
```

## Шаг 4: Deploy! 🚀

```bash
cargo shuttle deploy
```

Shuttle автоматически:
- ✅ Соберёт проект
- ✅ Создаст Docker контейнер
- ✅ Задеплоит в production
- ✅ Даст тебе URL

## Шаг 5: Получи URL

После деплоя увидишь что-то типа:

```
Service Name:  ai-recipe-engine
Deployment ID: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
Status:        running
Last Updated:  2025-12-25T20:00:00Z
URI:           https://ai-recipe-engine.shuttleapp.rs
```

## Шаг 6: Протестируй

```bash
# Health check
curl https://ai-recipe-engine.shuttleapp.rs/health | jq

# Примеры
curl https://ai-recipe-engine.shuttleapp.rs/examples | jq

# Принять решение
curl -X POST https://ai-recipe-engine.shuttleapp.rs/decide \
  -H "Content-Type: application/json" \
  -d '{
    "fridge_items": [...],
    "recipe_catalog": [...],
    "recipe_matches": [],
    "weekly_budget": {
      "weekly_limit": 100.0,
      "spent": 50.0,
      "currency": "USD"
    }
  }' | jq
```

---

## 🔄 Обновление

Когда внесёшь изменения:

```bash
cargo shuttle deploy
```

Shuttle автоматически обновит production!

---

## 📊 Мониторинг

```bash
# Посмотреть статус
cargo shuttle status

# Посмотреть логи
cargo shuttle logs

# Список проектов
cargo shuttle project list
```

---

## 💰 Стоимость

**Shuttle бесплатный tier:**
- ✅ 1 проект бесплатно
- ✅ Auto-scaling
- ✅ HTTPS из коробки
- ✅ Логи и мониторинг

**Paid tier (если понадобится):**
- $10-20/месяц
- Больше проектов
- Больше ресурсов

---

## 🎯 После деплоя

Твой AI Engine будет доступен:
```
https://ai-recipe-engine.shuttleapp.rs
```

Можешь использовать его из:
- ✅ Frontend (React/Next.js)
- ✅ Mobile app (iOS/Android)
- ✅ Другие сервисы
- ✅ Прямые API вызовы

---

## 🚨 Troubleshooting

### Проблема: "API key invalid"
```bash
# Получи новый ключ на https://console.shuttle.dev
cargo shuttle logout
cargo shuttle login --api-key <новый-ключ>
```

### Проблема: "Project name taken"
```bash
# Измени имя в Cargo.toml
name = "ai-recipe-engine-yourname"
```

### Проблема: "Build failed"
```bash
# Проверь локально
cargo build --release
cargo test

# Если работает локально, попробуй ещё раз
cargo shuttle deploy
```

---

## 📚 Ресурсы

- [Shuttle Documentation](https://docs.shuttle.dev)
- [Shuttle Examples](https://github.com/shuttle-hq/shuttle-examples)
- [Shuttle Discord](https://discord.gg/shuttle)

---

## ✅ Чеклист деплоя

- [ ] Получил API key
- [ ] Авторизовался (`cargo shuttle login`)
- [ ] Локально всё работает (`cargo test`)
- [ ] Задеплоил (`cargo shuttle deploy`)
- [ ] Получил URL
- [ ] Протестировал production API
- [ ] 🎉 Работает!

---

**Готов к деплою? Запусти:**

```bash
cargo shuttle deploy
```

🚀 **Let's go to production!**
