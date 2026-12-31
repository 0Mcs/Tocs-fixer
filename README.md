# Tocs-fixer

Small tweaks that make my day to day in Discord Phoenix easier, born out of things in Phoenix that bother me and I can't stand, I made it for myself, but anyone can use it

## Install Sunbird

1. Go to [sunbird.tools](https://sunbird.tools/) and pick your platform
2. On Linux, run:

   ```sh
   curl -fsSL https://assets.sunbird.tools/plugins/install-discord.sh | sh
   ```

3. Open Phoenix from Sunbird, on Windows, macOS and Android the installer from the page leaves everything ready

## Install Tocs-fixer

1. Download [Tocs-fixer.wasm](https://github.com/0Mcs/Tocs-fixer/releases/latest/download/Tocs-fixer.wasm)
2. In Phoenix, open the Sunbird settings, go to Plugins and press **Install from File**
3. Pick the `.wasm` and enable the plugin

## How it works

The plugin adds a button in the channel header, a shortcut and a settings page, every option turns on or off on its own, some parts run in the Sunbird loader, so they stay on even if the WebAssembly plugin is off

## Options

- **Header button**: button next to the member list to show or hide the channel list
- **Ctrl+Shift+C**: shortcut to show or hide the channel list
- **Stay collapsed**: remembers if the list was collapsed after a restart
- **Last channel per server**: when switching servers, opens the last channel you had open there
- **Hold Alt**: hold Alt to see the channel list while collapsed, it closes when you release it
- **Channel ID in header**: shows the channel ID instead of its name in the header, the eye next to it switches between name and ID and remembers the choice per server

## Shortcuts

- `Ctrl+Tab`: next server
- `Ctrl+Shift+Tab`: previous server
- `Alt+Down` and `Alt+Up`: next and previous channel
- `Alt+1` to `Alt+5`: jump to channel 1 to 5 of the server

The first four can be changed in the plugin settings

## Build

The plugin doesn't build on its own, it lives inside the Sunbird workspace, copy `Cargo.toml` and `src/` into `plugins/Tocs-fixer`, add `"Tocs-fixer"` to `plugins/Cargo.toml` and run:

```sh
cargo run --release -p plugin-pack -- plugins/Tocs-fixer --out dist
```
