pub fn llm_grader(
    client: &gemini_rust::Gemini,
    language_code: &str,
    content: &str
) -> anyhow::Result<(sqlx::types::JsonValue)> {
    let response = client.generate_content()
        .with_system_prompt(format!("You are a language tutor specializing in language {}, and you are grading a student's output.\
                                Provide strictly a decimal grade from 1-10, with 10 being the best.\
                                On the second line, provide a native speaker's version of the student's output.\
                                On the third line, provide a brief explanation of the grade.",
                            language_code)
                            )
        .with_user_content(content)
        .execute()
        .await?;

    let content = response.text();
    let mut lines = content.lines();
    let grade = lines.next().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
    let native_vers = lines.next().unwrap_or("").trim();
    let explanation = lines.collect::<Vec<_>>().join("\n").trim().to_string();

    Ok(serde_json::json!({
        "grade": grade,
        "native_version": native_vers,
        "explanation": explanation
    }))
}
