use reqwest::{redirect::Policy, Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    OpenAi,
    Claude,
    Gemini,
}

#[derive(Serialize)]
pub struct Answer {
    text: String,
    sources: Vec<Source>,
}

#[derive(Serialize)]
struct Source {
    title: String,
    url: String,
}

fn response_text(value: &Value, provider: &Provider) -> Answer {
    let mut sources = Vec::<Source>::new();
    let mut text = Vec::new();
    match provider {
        Provider::OpenAi => {
            for part in value["output"].as_array().into_iter().flatten()
                .flat_map(|item| item["content"].as_array().into_iter().flatten())
            {
                if part["type"] != "output_text" {
                    continue;
                }
                text.extend(part["text"].as_str());
                for citation in part["annotations"].as_array().into_iter().flatten() {
                    if citation["type"] != "url_citation" {
                        continue;
                    }
                    if let Some(url) = citation["url"].as_str() {
                        if !sources.iter().any(|source| source.url == url) {
                            sources.push(Source {
                                title: citation["title"].as_str().unwrap_or(url).to_string(),
                                url: url.to_string(),
                            });
                        }
                    }
                }
            }
        }
        Provider::Claude => {
            for part in value["content"].as_array().into_iter().flatten() {
                if part["type"] == "text" {
                    text.extend(part["text"].as_str());
                }
            }
        }
        Provider::Gemini => {
            for part in value["candidates"][0]["content"]["parts"].as_array().into_iter().flatten() {
                if part["thought"].as_bool() != Some(true) {
                    text.extend(part["text"].as_str());
                }
            }
        }
    }
    Answer { text: text.join("\n"), sources }
}

#[tauri::command]
pub async fn cloud_ai_ask(
    provider: Provider,
    model: String,
    api_key: String,
    prompt: String,
    web_search: bool,
) -> Result<Answer, String> {
    let key = api_key.trim();
    let model = model.trim();
    let prompt = prompt.trim();
    if key.is_empty() || key.len() > 2048 {
        return Err("Введи API-ключ выбранного провайдера.".into());
    }
    if model.is_empty() || model.len() > 120 || !model.bytes().all(|byte| {
        byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':')
    }) || !model.as_bytes()[0].is_ascii_alphanumeric() {
        return Err("Укажи идентификатор модели из кабинета провайдера.".into());
    }
    if prompt.is_empty() || prompt.chars().count() > 6000 {
        return Err("Введи запрос длиной до 6000 символов.".into());
    }

    let client = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|_| "Не удалось запустить сетевой клиент.".to_string())?;

    let request = match provider {
        Provider::OpenAi => {
            let mut body = json!({
                "model": model, "input": prompt,
                "store": false, "max_output_tokens": 2048
            });
            if web_search {
                body["tools"] = json!([{ "type": "web_search" }]);
                body["tool_choice"] = json!("required");
            }
            client.post("https://api.openai.com/v1/responses").bearer_auth(key).json(&body)
        }
        Provider::Claude => {
            client.post("https://api.anthropic.com/v1/messages")
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .json(&json!({
                    "model": model, "max_tokens": 2048,
                    "messages": [{"role": "user", "content": prompt}]
                }))
        }
        Provider::Gemini => {
            client.post(format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
            ))
                .header("x-goog-api-key", key)
                .json(&json!({
                    "contents": [{"role": "user", "parts": [{"text": prompt}]}],
                    "generationConfig": {"maxOutputTokens": 2048}
                }))
        }
    };
    let response = request.send().await.map_err(|error| {
        if error.is_timeout() {
            "Провайдер не ответил вовремя.".to_string()
        } else {
            "Запрос к провайдеру не дошёл. Проверь сеть и настройки подключения.".to_string()
        }
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(match status {
            StatusCode::BAD_REQUEST | StatusCode::NOT_FOUND =>
                "Провайдер отклонил запрос. Проверь модель и поддержку выбранного режима.".into(),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN =>
                "Доступ отклонён. Проверь API-ключ и разрешения для модели.".into(),
            StatusCode::TOO_MANY_REQUESTS =>
                "Достигнут лимит API. Проверь квоту или попробуй позже.".into(),
            _ => format!("Провайдер вернул HTTP {}.", status.as_u16()),
        });
    }
    let value = response.json().await.map_err(|_| "Не удалось прочитать ответ провайдера.".to_string())?;
    let answer = response_text(&value, &provider);
    if answer.text.trim().is_empty() {
        return Err("Провайдер вернул ответ без текста. Попробуй другой запрос или модель.".into());
    }
    Ok(answer)
}
