# Cloudflare Workers Automatic Deployment Setup

This guide explains how to set up automatic deployments for your Rust-based Telegram bot on Cloudflare Workers using GitHub Actions.

## Why GitHub Actions?

Cloudflare Pages doesn't have Rust/Cargo installed in the build environment, so we use GitHub Actions to:
1. Build the Rust code to WebAssembly
2. Deploy to Cloudflare Workers using Wrangler

Every push to `main` will automatically trigger a deployment!

## Prerequisites

1. A Cloudflare account
2. Your project pushed to GitHub
3. Telegram bot token from [@BotFather](https://t.me/botfather)

## Step 1: Get Cloudflare API Token

1. Go to [Cloudflare Dashboard → API Tokens](https://dash.cloudflare.com/profile/api-tokens)
2. Click **Create Token**
3. Use the **Edit Cloudflare Workers** template
4. Click **Continue to summary** → **Create Token**
5. **Copy the token** - you'll need it for GitHub secrets

## Step 2: Get Cloudflare Account ID

1. Go to [Cloudflare Dashboard](https://dash.cloudflare.com)
2. Click **Workers & Pages** in the sidebar
3. Copy your **Account ID** from the right sidebar

## Step 3: Create KV Namespace

```bash
# Install wrangler globally (if you haven't)
npm install -g wrangler

# Login to Cloudflare
wrangler login

# Create production KV namespace
wrangler kv:namespace create BOT_STATE

# Create preview KV namespace
wrangler kv:namespace create BOT_STATE --preview
```

You'll get output like:
```
{ binding = "BOT_STATE", id = "abc123..." }
{ binding = "BOT_STATE", preview_id = "xyz789..." }
```

Update `wrangler.toml` with these IDs:

```toml
[[kv_namespaces]]
binding = "BOT_STATE"
id = "abc123..."              # Your production ID
preview_id = "xyz789..."      # Your preview ID
```

## Step 4: Add Secrets to Wrangler

Add your Telegram bot token as a secret:

```bash
wrangler secret put TELEGRAM_BOT_TOKEN
```

When prompted, paste your bot token from BotFather.

## Step 5: Configure GitHub Secrets

1. Go to your GitHub repository
2. Click **Settings** → **Secrets and variables** → **Actions**
3. Click **New repository secret**
4. Add these two secrets:

   **Secret 1:**
   - Name: `CLOUDFLARE_API_TOKEN`
   - Value: The API token from Step 1

   **Secret 2:**
   - Name: `CLOUDFLARE_ACCOUNT_ID`
   - Value: The Account ID from Step 2

## Step 6: Verify GitHub Actions Workflow

The repository already includes `.github/workflows/deploy.yml` which:
- Installs Rust and Node.js
- Builds your Rust code to WebAssembly
- Deploys to Cloudflare Workers

The workflow runs automatically on every push to `main`!

## Step 7: Set Up Telegram Webhook

After your first deployment, get your worker URL from the GitHub Actions logs or Cloudflare dashboard. It will be something like:

```
https://ez-tg-bot.<your-subdomain>.workers.dev
```

Set up the webhook:

```bash
curl -X POST "https://api.telegram.org/bot<YOUR_BOT_TOKEN>/setWebhook" \
  -H "Content-Type: application/json" \
  -d '{"url": "https://ez-tg-bot.<your-subdomain>.workers.dev/"}'
```

## How It Works

### Automatic Deployments

1. You push code to `main` branch
2. GitHub Actions automatically:
   - Checks out your code
   - Installs Rust toolchain
   - Installs `worker-build`
   - Compiles Rust to WebAssembly
   - Deploys to Cloudflare Workers
3. Your bot is live with the new changes!

### Build Process

```
GitHub Push → GitHub Actions → Build Rust → Deploy to Cloudflare
```

The workflow:
1. Sets up Rust and Node.js
2. Runs `worker-build --release` to compile Rust to WASM
3. Uses `wrangler deploy` to push to Cloudflare

## Viewing Deployment Status

### GitHub Actions
1. Go to your repository on GitHub
2. Click the **Actions** tab
3. See all deployments and their status

### Cloudflare Dashboard
1. Go to [Cloudflare Dashboard](https://dash.cloudflare.com)
2. Click **Workers & Pages**
3. Find your `ez-tg-bot` worker
4. View deployment history and logs

## Viewing Logs

To see real-time logs from your worker:

```bash
wrangler tail
```

Or view logs in the Cloudflare dashboard.

## Testing Locally

Before pushing, test locally:

```bash
# Install dependencies
npm install

# Run locally with wrangler
npm run dev
```

This starts a local server. You can test with:

```bash
curl -X POST http://localhost:8787/ \
  -H "Content-Type: application/json" \
  -d '{"message": {"chat": {"id": 123}, "text": "/start"}}'
```

## Troubleshooting

### Deployment fails in GitHub Actions

**Check the Actions tab** for error messages. Common issues:

1. **Missing secrets**: Verify `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` are set
2. **KV namespace not found**: Make sure you created the KV namespace and updated `wrangler.toml`
3. **Build errors**: Check that your code compiles locally with `cargo check`

### Bot doesn't respond

1. **Check webhook**: Verify webhook is set correctly:
   ```bash
   curl https://api.telegram.org/bot<TOKEN>/getWebhookInfo
   ```

2. **Check secrets**: Verify `TELEGRAM_BOT_TOKEN` is set:
   ```bash
   wrangler secret list
   ```

3. **Check logs**: Use `wrangler tail` to see errors

### "cargo: not found" error

This error happens when trying to build on Cloudflare Pages. **Solution**: Use GitHub Actions instead (this guide).

## Manual Deployment

If you prefer to deploy manually instead of automatic deployments:

```bash
# Build
npm run build

# Deploy
npm run deploy
```

## Alternative: Local Wrangler Deployment

You can also deploy directly from your machine:

```bash
# One-time setup
wrangler login

# Deploy
wrangler deploy
```

This bypasses GitHub Actions but requires manual deployment each time.

## Next Steps

- **Monitor your bot**: Use `wrangler tail` to see live logs
- **Add features**: Modify the bot modules in `src/bots/`
- **Update data**: Edit `data/questions.json` or `data/inline_menu.json`
- **Push changes**: Every push to `main` automatically deploys!

## Summary

✅ Rust code builds in GitHub Actions (has Rust installed)  
✅ Automatic deployment on every push to `main`  
✅ Secrets managed securely in GitHub and Cloudflare  
✅ KV storage for user state persistence  
✅ Real-time logs with `wrangler tail`  

Your bot is now set up for continuous deployment! 🚀


## Step 3: Configure Build Settings

In the build configuration page:

### Framework preset
- Select: **None** (or leave as default)

### Build command
```bash
npm run build
```

### Build output directory
```
build
```

### Root directory
- Leave empty (or `/` if your project is in a subdirectory)

### Environment variables (build)
- You don't need any build-time environment variables for this project

## Step 4: Configure Production Environment Variables

After creating the project, you need to add your secrets:

1. Go to your Pages project in the Cloudflare dashboard
2. Click **Settings** → **Environment variables**
3. Add the following **Production** variable:
   - **Variable name**: `TELEGRAM_BOT_TOKEN`
   - **Value**: Your bot token from BotFather
   - **Type**: Select **Secret** (encrypted)

## Step 5: Bind KV Namespace to Pages

1. In your Pages project settings, go to **Settings** → **Functions**
2. Scroll to **KV namespace bindings**
3. Click **Add binding**
   - **Variable name**: `BOT_STATE`
   - **KV namespace**: Select the namespace you created earlier
4. Click **Save**

## Step 6: Deploy

1. Click **Save and Deploy**
2. Cloudflare will automatically:
   - Clone your repository
   - Install dependencies (`bun install` or `npm install`)
   - Run the build command (`npm run build`)
   - Deploy your worker

## Step 7: Set Up Telegram Webhook

After deployment, you'll get a URL like: `https://ez-tg-bot.pages.dev`

Set up the webhook:

```bash
curl -X POST "https://api.telegram.org/bot<YOUR_BOT_TOKEN>/setWebhook" \
  -H "Content-Type: application/json" \
  -d '{"url": "https://your-project.pages.dev/"}'
```

## Automatic Deployments

Now, every time you push to your main branch:
1. Cloudflare automatically detects the change
2. Runs the build process
3. Deploys the new version
4. Your bot is updated with zero downtime!

## Build Process Explained

The build process works as follows:

1. **Install Node dependencies**: `bun install` or `npm install`
   - Installs `wrangler` and `esbuild`

2. **Run build command**: `npm run build`
   - Executes: `cargo install -q worker-build && worker-build --release`
   - Installs the `worker-build` tool (Rust → WASM compiler)
   - Compiles your Rust code to WebAssembly
   - Generates JavaScript shim in `build/worker/shim.mjs`

3. **Deploy**: Cloudflare deploys the generated files

## Troubleshooting

### Build fails with "worker-build: not found"
- **Solution**: Make sure `package.json` has the correct build command:
  ```json
  "build": "cargo install -q worker-build && worker-build --release"
  ```

### Build times out
- **Solution**: The first build installs `worker-build` which can take time. Subsequent builds are faster as Cloudflare caches dependencies.

### KV namespace not found
- **Solution**: Make sure you've bound the KV namespace in Pages settings (Settings → Functions → KV namespace bindings)

### Bot doesn't respond
- **Solution**: 
  1. Check that the webhook is set correctly
  2. Verify `TELEGRAM_BOT_TOKEN` is set in environment variables
  3. Check the Cloudflare Pages logs for errors

## Viewing Logs

To view real-time logs:

1. Go to your Pages project
2. Click on a deployment
3. Click **View logs** or use `wrangler tail`:

```bash
wrangler pages deployment tail
```

## Preview Deployments

Cloudflare automatically creates preview deployments for:
- Pull requests
- Non-production branches

Each preview gets its own URL, perfect for testing before merging!

## Alternative: Deploy via Wrangler CLI

If you prefer manual deployments:

```bash
# Deploy to production
npm run deploy

# Or directly with wrangler
wrangler deploy
```

This is useful for:
- Quick testing
- When you don't want automatic deployments
- Deploying from your local machine
