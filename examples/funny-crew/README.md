# Get Started

## Провайдеры

```sh
# API
https://router.huggingface.co/v1
http://192.168.0.100:11434
...
```

### Эмбеддингов

1. Работают:
   - OpenRouter
     - nvidia/llama-nemotron-embed-vl-1b-v2:free (плохо с русским)
     - ...
   - Ollama
     - paraphrase--multilingual / 768
     - evilfreelancer/enbeddrus / 768
     - snowflake-arctic-embed2 / 1024
     - ...
   - Hugging Face
      - [multilingual-e5-base](https://huggingface.co/intfloat/multilingual-e5-base) / ...
      - [Octen-Embedding-0.6B](https://huggingface.co/Octen/Octen-Embedding-0.6B) / ...
   - OpenAI:
     - text-embedding-multilingual-e5-large / 1024
     - ...
2. Не проверял:
   - jeffh/intfloat-multilingual-e5-large-instruct:q8_0 / 1024
   - multilingual-e5-small
   - ...
3. Не работают:
   - bge-m3
   - nomic-embed-text
   - mxbai-embed-large-v1
   - sbert-nepali-sevabot
   - qwen3-embedding-0.6b
   - rubert-mini-uncased
   - ...

### Чата

1. Работают:
   - OpenRouter
     - openai/gpt-oss-120b:free
     - openrouter/free (быстрая, берёт рандомную модель)
     - z-ai/glm-4.5-air:free (77B)
     - ...
   - Ollama
     - gemma4:e2b
     - nemotron-3-nano:4b
     - ...
   - Hugging Face
     - moonshotai/Kimi-K2-Instruct-0905:novita
     - ...
2. Не проверял:
   - OpenRouter
     - google/gemma-4-31b-it:free (19B)
     - ...
   - Ollama
     - ...
3. Не работают:
   - OpenRouter
     - liquid/lfm-2.5-1.2b-instruct:free
     - deepseek/deepseek-v4-flash:free (размышляет и отвечает неправильно)
     - z-ai/glm-4.5-air:free (не даёт результата)
     - google/gemma-3n-e2b-it:free (80K)
     - qwen/qwen3-coder:free (800M)
     - liquid/lfm-2.5-1.2b-thinking:free
     - nvidia/nemotron-3-super-120b-a12b:free (толстая)
   - Ollama
     - ...

## Материалы для изучения

- [старый рейтинг MTEB](https://huggingface.co/spaces/mteb/leaderboard_legacy)
- [новый рейтинг MTEB (нет конкретно русского)](https://huggingface.co/spaces/mteb/leaderboard)
- [как выбрать embedding модель](https://habr.com/ru/articles/885196/)
- [новый бенчмарк RTEB](https://ai-manual.ru/article/rteb-novyij-benchmark-dlya-otsenki-embedding-modelej---pochemu-staryie-metriki-vrut/)
- [сравнение моделей и интересные комментарии](https://habr.com/ru/articles/961972/)

## Схема потенциальной базы данных (EN)

```sh
https://dbdiagram.io/d/Diplom-69b7d395fb2db18e3b8c2f10
```
