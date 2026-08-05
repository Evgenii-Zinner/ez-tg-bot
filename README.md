# EZ Telegram Bot

A modular Telegram bot framework built for Cloudflare Workers using Rust.

## Features

This bot demonstrates various Telegram interaction patterns:

- **Menu-driven navigation** - Custom keyboards for easy user navigation
- **Q&A Bot** - Load questions and answers from JSON files
- **Multi-step Forms** - Collect user information across multiple messages with state management
- **Inline Keyboards** - Interactive buttons with callback queries
- **State Management** - Persistent user state using Cloudflare KV storage
- **External Notifications API** - An HTTP endpoint for forwarding messages from websites directly to your Telegram chat.

## Architecture

The bot uses a state machine pattern where each user has a current state (e.g., "main_menu", "qna", "form_step_1") that determines how their messages are interpreted and handled.

### Project Structure

```
src/
├── lib.rs              # Main entry point and routing logic
├── telegram.rs         # Telegram API wrapper and types
├── state_machine.rs    # User state management with KV storage
└── bots/
    ├── mod.rs          # Bot modules
    ├── main_menu.rs    # Main menu handler
    ├── qna.rs          # Q&A bot implementation
    ├── form.rs         # Multi-step form handler
    └── inline_demo.rs  # Inline keyboard demo
```

## Setup

> **📘 For automatic deployments on Cloudflare Pages, see [DEPLOYMENT.md](DEPLOYMENT.md)**

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Node.js](https://nodejs.org/)
- [Wrangler CLI](https://developers.cloudflare.com/workers/wrangler/install-and-update/)
- A Telegram Bot Token (get one from [@BotFather](https://t.me/botfather))

### Manual Deployment

1. Clone this repository
2. Install dependencies:
   ```bash
   npm install
   ```

3. Configure your required Cloudflare secrets/variables:
   ```bash
   wrangler secret put TELEGRAM_BOT_TOKEN
   # Required for External Notifications API:
   wrangler secret put OWNER_CHAT_ID
   wrangler secret put API_SECRET_TOKEN
   ```
   *Note: If you plan to use the API on a specific domain, you can set the `ALLOWED_ORIGIN` environment variable (e.g. `ALLOWED_ORIGIN="yourdomain.com"`). If omitted, it defaults to `*` to allow any domain.*

4. Create a KV namespace for state storage:
   ```bash
   wrangler kv:namespace create BOT_STATE
   ```
   
   Update `wrangler.toml` with the KV namespace ID.

5. Deploy to Cloudflare Workers:
   ```bash
   wrangler deploy
   ```

6. Set up the webhook:
   ```bash
   curl -X POST https://api.telegram.org/bot<YOUR_BOT_TOKEN>/setWebhook \
     -H "Content-Type: application/json" \
     -d '{"url": "https://your-worker.workers.dev/"}'
   ```

## External Notifications API

The bot includes an endpoint at `POST /api/notify` to forward form submissions or notifications directly to your Telegram chat.

### Requirements

To use this feature, the following secrets must be configured via `wrangler`:
* `OWNER_CHAT_ID`: Your exact Telegram Chat ID (you can get this by typing `/start` to your bot).
* `API_SECRET_TOKEN`: A secret password used to authenticate requests from your frontend.
* `ALLOWED_ORIGIN` *(optional)*: Limits CORS requests to a specific domain and its subdomains (e.g., `ezinner.com`). If not set, it defaults to `*`.

### Example Client-side Implementation

Drop this snippet into your frontend to send messages to the bot:

```javascript
async function sendTelegramNotification(source, contact, message) {
    const WORKER_URL = "https://your-worker.workers.dev/api/notify";
    const API_SECRET_TOKEN = "YOUR_SUPER_SECRET_TOKEN";

    try {
        const response = await fetch(WORKER_URL, {
            method: "POST",
            headers: {
                "Content-Type": "application/json",
                "Authorization": `Bearer ${API_SECRET_TOKEN}`
            },
            body: JSON.stringify({
                source: source,
                contact: contact,
                message: message
            })
        });

        return response.ok;
    } catch (error) {
        console.error("Error sending notification:", error);
        return false;
    }
}
```

## Data Files

The bot loads configuration from JSON files in the `data/` directory:

- `questions.json` - Questions and answers for the Q&A bot
- `inline_menu.json` - Menu structure for the inline keyboard demo

## License

MIT License - see [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
