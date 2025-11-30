# MCP QuickBar - Setup Guide

## Quick Start

Follow these steps to get MCP QuickBar running on your machine.

### 1. Install Dependencies

```bash
npm install
```

### 2. Configure Environment Variables

Copy the example environment file:

```bash
cp .env.example .env
```

Then edit `.env` and add your actual API keys:

```env
ANTHROPIC_API_KEY=sk-ant-api03-...
GITHUB_TOKEN=ghp_...
SERPER_API_KEY=...

# For Vite (frontend access)
VITE_SERPER_API_KEY=...
VITE_GITHUB_TOKEN=...
VITE_ANTHROPIC_API_KEY=...
```

### 3. Run Development Server

```bash
npm run dev
```

This will:
- Start the Vite dev server on port 5173
- Launch the Tauri app
- Enable hot-reload for both frontend and backend

### 4. Build for Production

```bash
npm run build
```

The built application will be in `src-tauri/target/release/`.

## Getting API Keys

### Anthropic API Key
1. Go to [Anthropic Console](https://console.anthropic.com/)
2. Sign up or log in
3. Navigate to API Keys
4. Create a new key

### GitHub Token
1. Go to [GitHub Settings > Tokens](https://github.com/settings/tokens)
2. Click "Generate new token (classic)"
3. Select scopes: `repo`, `read:user`
4. Generate and copy the token

### Serper API Key
1. Go to [Serper.dev](https://serper.dev/)
2. Sign up for a free account (2,500 searches/month)
3. Copy your API key from the dashboard

## Troubleshooting

### Port 5173 already in use
Kill the process using the port:
```bash
lsof -ti:5173 | xargs kill -9
```

### Rust compilation errors
Make sure you have the latest Rust toolchain:
```bash
rustup update
```

### Missing dependencies
Clean install:
```bash
rm -rf node_modules package-lock.json
npm install
```

## Project Structure

```
mcp-quickbar/
├── src/                    # Frontend source
│   ├── index.html         # Main HTML
│   ├── main.js            # UI logic
│   ├── mcp-setup.js       # MCP tools configuration
│   ├── styles.css         # Styling
│   └── assets/            # Images and icons
├── src-tauri/             # Rust backend
│   ├── src/
│   │   └── main.rs        # Tauri entry point
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── .env                   # API keys (DO NOT COMMIT!)
├── .env.example           # Template for .env
├── package.json           # Node dependencies
└── vite.config.js         # Vite configuration
```

## Available Scripts

- `npm run dev` - Start development server
- `npm run build` - Build for production
- `npm run tauri` - Run Tauri CLI commands

## Next Steps

1. ✅ Install dependencies
2. ✅ Configure API keys
3. ✅ Run the app
4. 🚀 Start building!

## Resources

- [Tauri Documentation](https://tauri.app/)
- [MCP Documentation](https://modelcontextprotocol.io/)
- [Anthropic API Docs](https://docs.anthropic.com/)
