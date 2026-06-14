use pyo3::prelude::*;

#[pyfunction]
fn tokenize(text: String) -> PyResult<Vec<String>> {
    let mut tokens = Vec::new();
    let mut current_token = String::new();
    let mut last_char_was_alphanumeric = false;

    for c in text.chars() {
        if c.is_alphanumeric() {
            if !last_char_was_alphanumeric && !current_token.is_empty() {
                tokens.push(current_token.clone());
                current_token.clear();
            }
            current_token.push(c);
            last_char_was_alphanumeric = true;
        } else {
            if !current_token.is_empty() {
                tokens.push(current_token.clone());
                current_token.clear();
            }
            tokens.push(c.to_string());
            last_char_was_alphanumeric = false;
        }
    }

    if !current_token.is_empty() {
        tokens.push(current_token);
    }

    Ok(tokens)
}

#[pymodule]
fn rust_tokenizer(_py: Python, m: &PyModule) -> PyResult<() {
    m.add_function(wrap_pyfunction!(tokenize, m)?)?;
    Ok(())
}
