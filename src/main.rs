use axum::{
    Router,
    extract::Form,
    response::{Html, IntoResponse},
    routing::get,
};
use serde::Deserialize;
use serde_json;
mod prompt;
use prompt::Prompt;

#[tokio::main]
async fn main() {
    let app: Router<()> = Router::new()
        .route("/", get(|| async { "To send a promt go to /generate" }))
        .route("/generate", get(get_generate).post(post_generate));

    let listener: tokio::net::TcpListener =
        tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}

async fn get_generate() -> Html<&'static str> {
    Html(
        r#"
        <!DOCTYPE html>
        <html>
            <head>
                <title>llm api proxy</title>
            </head>
            <body>
                <h1>Enter your prompt</h1>
                <form action="/generate" method="post">
                    <textarea name="prompt" rows="6" cols="50"></textarea><br>
                    <button type="submit">Generate</button>
                </form>            
            </body>
        </html>
    "#,
    )
}

#[derive(Deserialize)]
struct PromptInput {
    prompt: String,
}

async fn post_generate(Form(data): Form<PromptInput>) -> impl IntoResponse {
    let prompt: Prompt = {
        Prompt {
            model: "llama3.2:latest".to_string(),
            prompt: data.prompt.clone(),
            stream: false,
        }
    };

    let prompt_json = serde_json::to_string_pretty(&prompt).unwrap_or_else(|_| "{}".to_string());

    let api_response = match send_post(prompt_json.to_string()).await {
        Ok(bod) => bod,
        Err(e) => "ErrR".to_string(),
    };

    Html(format!(
        "<h1>You submitted:</h1>
            <p>{}</p>
            <p><a href=\"/generate\">Back</a></p>
            <br>
            <p>json:{}</p>
            <br>
            <p>Response: {} </p>",
        html_escape::encode_text(&data.prompt),
        html_escape::encode_text(&prompt_json),
        html_escape::encode_text(&api_response)
    ))
}

async fn send_post(request_data: String) -> Result<String, reqwest::Error> {
    let client = reqwest::Client::new();
    let response = client
        .post("http://127.0.0.1:11434/api/generate")
        .body(request_data)
        .send()
        .await?;

    let body = response.text().await?;

    Ok(body)
}
