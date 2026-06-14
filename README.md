# Subword Tokenizer with Character-Level Awareness

This project provides a sophisticated tokenizer that segments text into subwords while intelligently incorporating character-level context. Built with a Rust core and Python bindings, it offers efficient and nuanced text processing capabilities.

## Features

*   Subword segmentation algorithm
*   Character-level context tracking
*   Python bindings for Rust core

## Setup

1.  Install Python dependencies:
    ```bash
    pip install -r requirements.txt
    ```
2.  Build and install the Rust core with Python bindings:
    ```bash
    maturin develop
    ```

## Usage

Run the tokenizer using the provided Python script:

```bash
python tokenizer.py
```

## License

This project is licensed under the MIT License.
