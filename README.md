# Locomo Music for VioletOS

A native Rust music player for **VioletOS** (`720×1600` touch portrait) modeled after **Locomo Music** for Mac and iPad — with local persistent offline track storage, smooth momentum scrolling, two-way favorites sync, and Mac-powered song generation.

## Features
- **Signature Locomo UI**: Acid Yellow (`#cde50b`) Light Mode and Ink & Yellow (`#191919`) Dark Mode with one-tap toggle.
- **Favorites Hero Card & 2-Column Stations Grid**: All 18 Locomo stations with track counts, `NEW` badges for unplayed songs, and a live download progress bar on the Favorites card.
- **Smooth Momentum-Scrolling Playlists**: Full touch-drag + inertial scrolling across all tracks, live on-screen keyboard search, `On Moto` local badges, and two-way `♥` favorite syncing with your Mac's `music.sqlite`.
- **Offline Local Playback (`/data/locomo/tracks/`)**: Downloads compact `24 kbps` MP3s persistently to the handset (with automatic non-favorite LRU eviction if heap/storage is tight) so your favorites play instantly offline across restarts.
- **Persistent Mini-Player & Full-Screen Now Playing**: Rotating Locomo vinyl centerpiece, 16-band live spectrum analyzer (`symphonia` MP3 decode → 48 kHz PCM `/dev/violet/audio`), Shuffle/Repeat, queue auto-advance, and touch-draggable volume slider.
- **Mac Studio (`Generate` tab)**: Trigger One Song, Continuous, or Overnight generation on your paired Mac's Locomo Music app over HTTPS from any Wi-Fi network.

## Building & Installing on VioletOS

Copy this folder into your VioletOS `build/agent-workspace/apps/locomo/`, set your Mac server URL and auth header at compile time, and build + install live via Violet Agent:

```sh
LOCOMO_SERVER_URL="https://your-tunnel.example.com" \
LOCOMO_AUTH_HEADER="Bearer your-token" \
  ./build locomo

open -a "$HOME/Applications/Violet Agent.app" --args \
  --install "locomo=$VIOLET_REPO/build/agent-workspace/target/agent-out/locomo"
```

## License

MIT
