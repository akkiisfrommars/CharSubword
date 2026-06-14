import rust_tokenizer

def tokenize(text):
    return rust_tokenizer.tokenize(text)

if __name__ == "__main__":
    text = "This is a sample sentence."
    tokens = tokenize(text)
    print(f"Original text: {text}")
    print(f"Tokens: {tokens}")
