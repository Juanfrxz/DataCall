# DataCall para Windows

Cliente de comunicación de DataGlobal basado en [Rusty Teams](https://github.com/danieldaeschle/rusty-teams) de Daniel Däschle, revisión base `2a2d1765`. Versión interna para pruebas de Windows x64. Conserva la [licencia MIT original](LICENSE). Es un cliente independiente que mantiene una sesión de Teams web en segundo plano mediante WebView2.

## Instalación

Consulta la [guía para Windows](DATACALL-WINDOWS.txt). Cada persona inicia sesión con su propia cuenta. No distribuyas bases de datos, informes de llamadas ni carpetas de perfil. El identificador interno `local-ms` conserva las sesiones anteriores. El programa usa un perfil de demostración separado con `DataCall.exe --demo`.

## Diferencias de esta versión

- La interfaz y el ejecutable se identifican como DataCall. El nombre interno de compilación sigue siendo `teams` para conservar las herramientas del proyecto.
- Se limitan los destinos de red de la aplicación mediante [una lista de dominios de Microsoft](crates/session/src/local_network.rs). No se instala un cortafuegos de sistema. La autenticación federada con terceros o algunos archivos pueden no funcionar. MCP, agentes, calendarios externos y el actualizador están deshabilitados.
- El módulo de llamadas se optimiza en el perfil de desarrollo. La compilación de Windows incorpora ONNX Runtime para efectos locales.
- Si WebRTC no puede iniciar la salida de audio elegida en Windows, el reproductor alternativo usa WASAPI compartido en el mismo dispositivo y deja la conversión de formato al sistema. No modifica el volumen ni el micrófono.
- La caché SQLite local no añade cifrado propio. Antes de un despliegue empresarial se recomienda validar las políticas de la organización, la distribución firmada y las llamadas en los equipos de destino.

## Compilar

Se necesita PowerShell 7, Rust estable para MSVC x64, herramientas C++ de Visual Studio y Windows SDK con FXC. La versión de desarrollo se probó con Rust 1.100.1. Desde una consola de herramientas nativas x64, ejecuta `pwsh -File scripts/build-datacall.ps1`. El resultado se escribe en `dist/DataCall`. Usa `-Offline` con las dependencias y bibliotecas nativas preparadas. Se admiten `LK_CUSTOM_WEBRTC` y `CALLING_ONNXRUNTIME_DLL` para proporcionar las bibliotecas de forma local. El modo offline de Cargo no evita descargas realizadas por scripts externos de compilación.

La [documentación original](README.upstream.md) se conserva como referencia técnica. Sus lanzamientos y actualizaciones corresponden al proyecto original.

## Verificación local

- `cargo run --locked -p calling --example check_playout -- --all` inicia cada salida sin abrir el micrófono.
- `cargo run --locked -p calling --example playout_loopback -- --tone` conecta dos extremos WebRTC locales y reproduce un tono breve. Verifica recepción de paquetes, energía de audio y estado de reproducción.
- `cargo run --locked -p calling --example camera_fps` usa vídeo sintético de forma predeterminada.
- En `vendor/webrtc-sys`, compila y ejecuta `tests/shared_playout_win.cpp` con MSVC para comprobar apertura, cancelación, error de dispositivo y liberación de recursos.

Para distribuir, incluye el archivo de licencia y avisos de los componentes junto al ejecutable. No se incluyen credenciales ni ajustes de usuarios en la compilación.
