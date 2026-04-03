<div align="center">

# 🦆 DaffySurfer

**AI-Ready Web Scraping & Markdown Conversion Service**

[![Rust](https://img.shields.io/badge/Rust-black?style=for-the-badge&logo=rust&logoColor=#E57324)](https://www.rust-lang.org/)
[![Actix](https://img.shields.io/badge/Actix--Web-black?style=for-the-badge&logo=actix)](https://actix.rs/)
[![Status: Work in Progress](https://img.shields.io/badge/Status-WIP-orange?style=for-the-badge)]()

> [!CAUTION]
> This project is currently under active development and is a work in progress. Features may change, and the API is not yet stable.

</div>

---

DaffySurfer is a high-performance, drop-in web scraping and content conversion service built with **Rust** using the **Actix-Web** framework. It's specifically designed to streamline data ingestion for AI pipelines by providing clean, structured content—optionally converted to Markdown—directly from web pages. 

This service aims to simplify the process of gathering and preparing web data for various AI applications, such as **RAG (Retrieval-Augmented Generation)**, **summarization**, and **data analysis**.

## ✨ Features

- **🕸️ Intelligent Web Scraping:** Efficiently extracts content from specified URLs.
- **🤖 AI-Optimized Content Processing:** Process scraped content for better AI consumption (`ai_agent_parsing`), including markdown conversion and cleaning.
- **🔌 Drop-in Service:** Easily integrate into existing AI workflows and applications.
- **📚 OpenAPI Documentation:** Comprehensive and interactive API documentation via Swagger UI.
- **🩺 Health Checks:** Built-in endpoint to monitor service availability.

## 🚀 Getting Started

### Prerequisites

Make sure you have [Rust and Cargo](https://rustup.rs/) installed.

### Installation & Execution

1. **Clone the repository:**
   ```bash
   git clone https://github.com/your-repo/DaffySurfer.git
   cd DaffySurfer
   ```

2. **Run the application:**
   ```bash
   cargo run
   ```
   *The application will start on `http://127.0.0.1:8080`.*

---

## 📡 API Reference

Explore the interactive Swagger UI documentation at:
👉 **[`http://127.0.0.1:8080/swagger-ui/`](http://127.0.0.1:8080/swagger-ui/)**

### 🌐 Endpoints

#### `POST /api/web_scrape`
The primary endpoint for initiating web scraping and content processing. Fetches web content and prepares it for AI pipelines.

**Request Body:**
```json
{
  "url": "https://example.com",
  "selector": "article.main-content", 
  "ai_agent_parsing": true
}
```

| Parameter          | Type      | Description                                                                                                  |
| :----------------- | :-------- | :----------------------------------------------------------------------------------------------------------- |
| `url`              | `string`  | **Required.** The URL of the webpage to scrape.                                                              |
| `selector`         | `string`  | **Optional.** A CSS selector to target specific elements on the page.                                        |
| `ai_agent_parsing` | `boolean` | **Optional (Defaults to false).** If `true`, performs additional processing (e.g., Markdown conversion) optimized for AI models. |

**Response:**
```json
{
  "text": "Work in progress... here you will receive the text of https://example.com",
  "markdown": "Work in progress... here you will receive the markdown of https://example.com"
}
```

#### `GET /health`
A simple health check endpoint to verify the service's operational status.

**Response:**
```text
Healthy
```

---

## 🛠️ Technologies Used

- **[Rust](https://www.rust-lang.org/)** - Fast, reliable, and memory-safe programming language.
- **[Actix-Web](https://actix.rs/)** - A powerful, pragmatic, and extremely fast web framework for Rust.
- **[Utoipa](https://github.com/juhaku/utoipa)** - OpenAPI documentation generator.
- **[Serde](https://serde.rs/)** - Serialization and deserialization framework.

<div align="center">
  <i>Built with 🦀 and 🦆 for the modern AI web.</i>
</div>
