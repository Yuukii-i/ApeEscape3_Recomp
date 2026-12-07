# Discord Rich Presence Setup

Ape Escape 3 (PC recomp) includes built-in Windows Discord Rich Presence over Discord's local IPC named pipes (`\\.\pipe\discord-ipc-0..9`). No external SDK or third-party DLL is required, and no personal data (user names, paths, or machine info) is sent.

## 1. Create a Discord Application (skip if you already have one)

1. Open the [Discord Developer Portal](https://discord.com/developers/applications) and sign in.
2. Click **New Application**, name it (for example, `Ape Escape 3`), and click **Create**.
3. On the **General Information** page, copy the **Application ID** (you do **not** need the Public Key for local Rich Presence).

## 2. Upload the Cover / Logo Art Asset

1. In your application's left sidebar, open **Rich Presence** -> **Art Assets**.
2. Click **Add Image(s)** and upload a square image (at least `512x512` PNG/JPG recommended).
3. Name the asset **`logo`** (lowercase) and click **Save Changes**.
   - Note: Discord can take a few minutes to propagate newly uploaded art assets.

## 3. Configure `discord.ini`

1. Copy `discord.ini.example` in the game's working directory to `discord.ini`.
2. Edit `discord.ini`:

```ini
enabled = 1
client_id = YOUR_APPLICATION_ID_HERE
large_image = logo
large_text = Ape Escape 3
details = Playing
state =
```

- Leaving `discord.ini` missing, setting `enabled = 0`, or leaving `client_id` empty disables the feature completely.
- `details` and `state` are optional (any field shorter than 2 characters or left empty is omitted).

## 4. What to Expect

- **Game open + Discord running:** Within a moment of starting the game, the console logs `[discord] connected` and your Discord profile shows **Playing \<App Name\>** with the `details` text (`Playing`), the `logo` image, and an elapsed play timer from game start.
- **Discord closed at launch:** The game runs normally without blocking or spamming errors, and retries connecting silently every 15 seconds if you open Discord later.
- **Game closed:** The activity is cleared automatically before the process exits.
- **Feature disabled / misconfigured:** The console logs `[discord] off: <reason>` once and no background thread is started.
- **Non-Windows platforms:** Discord Rich Presence is a no-op.
