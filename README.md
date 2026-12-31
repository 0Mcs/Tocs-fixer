# Tocs-fixer

Ajustes para Discord que hacen más cómodo el día a día de su creador. Nació para arreglar varias cosas de Discord que le molestan y no puede soportar. Es un plugin personal, pero cualquiera puede usarlo.

## Instalar Sunbird

1. Entra a [sunbird.tools](https://sunbird.tools/) y elige tu plataforma.
2. En Linux, ejecuta:

   ```sh
   curl -fsSL https://assets.sunbird.tools/plugins/install-discord.sh | sh
   ```

3. Abre Discord desde Sunbird. En Windows, macOS y Android el instalador de la página deja todo listo.

## Instalar Tocs-fixer

1. Descarga [Tocs-fixer.wasm](https://github.com/0Mcs/Tocs-fixer/releases/latest/download/Tocs-fixer.wasm).
2. En Discord, abre los ajustes de Sunbird, entra a Plugins y pulsa **Install from File**.
3. Elige el `.wasm` y activa el plugin.

## Cómo funciona

El plugin añade un botón en el header del canal, un atajo y una página de ajustes. Cada opción se activa o desactiva por separado. Algunas corren en el loader de Sunbird, así que siguen activas aunque el plugin de WebAssembly se desactive.

## Opciones

- **Header button**: botón al lado de la lista de miembros para mostrar u ocultar la lista de canales.
- **Ctrl+Shift+C**: atajo para mostrar u ocultar la lista de canales.
- **Stay collapsed**: recuerda si la lista estaba colapsada al reiniciar.
- **Last channel per server**: al cambiar de servidor, abre el último canal que tenías abierto ahí.
- **Hold Alt**: mantén Alt para ver la lista de canales aunque esté colapsada. Se cierra al soltarlo.
- **Channel ID in header**: muestra el ID del canal en el header en vez del nombre. El ojo de al lado alterna entre nombre e ID y recuerda la elección por servidor.

## Atajos

- `Ctrl+Tab`: siguiente servidor.
- `Ctrl+Shift+Tab`: servidor anterior.
- `Alt+Abajo` y `Alt+Arriba`: siguiente y anterior canal.
- `Alt+1` a `Alt+5`: salta al canal 1 a 5 del servidor.

Los cuatro primeros se pueden cambiar en los ajustes del plugin.

## Compilar

El plugin no compila por su cuenta: vive dentro del workspace de Sunbird. Copia `Cargo.toml` y `src/` en `plugins/Tocs-fixer`, añade `"Tocs-fixer"` a `plugins/Cargo.toml` y ejecuta:

```sh
cargo run --release -p plugin-pack -- plugins/Tocs-fixer --out dist
```
