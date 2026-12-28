# Diagnóstico de compatibilidad: Intel Arc A750

Fecha: 28 de diciembre de 2026

## Resumen

La copia de Suspect está basada en `DKSus17/Suspect` commit `1d1b2ed560bb4c01b2a340a40fea2f405839a1d2`. No se añadieron archivos del juego ni se publicaron releases.

El equipo de referencia observado es Intel Arc A750, driver `32.0.101.9261`, Ryzen 5 5500 y 16 GB de RAM. `dxdiag` informa WDDM 3.2, niveles D3D hasta 12_2, 8,098 MB de memoria dedicada y pantalla 1920×1080 a 120 Hz. El driver supera el umbral de advertencia que el launcher conoce para Intel (`32.0.101.6877`).

Eso no confirma los requisitos completos de Native: los datos disponibles no incluyen los tiers de resource binding/tiled, Shader Model 6.6 ni Enhanced Barriers. Tampoco se confirmó si ReBAR está activo. No se ejecutó el juego.

## Diagnóstico

1. **Compatibilidad probable, sondeo pendiente.** Native comprueba D3D12 FL 12_0, Shader Model 6.6, binding tier 3, tiled resources tier 2, mesh shaders y Enhanced Barriers. DXR 1.1 es opcional; GPU upload heaps/ReBAR no bloquean el arranque. Los requisitos están en `docs/COMPATIBILITY.md`.

2. **Registrar ReBAR por separado.** Intel recomienda tenerlo activo para el rendimiento óptimo de Arc A-series, aunque la GPU funciona sin él. Native puede copiar recursos cuando no dispone de GPU upload heaps. El estado de esta máquina sigue sin verificar. [Intel: Arc A-series y Resizable BAR](https://www.intel.com/content/www/us/en/support/articles/000092416/graphics.html).

3. **Los HRESULT necesitan etapa y motivo.** Microsoft define `0x887A0006` (`DEVICE_HUNG`) como fallo asociado a comandos mal formados; `0x887A0005` (`DEVICE_REMOVED`) requiere obtener el motivo del dispositivo; `0x887A0020` (`DRIVER_INTERNAL_ERROR`) indica que el driver pasó al estado de dispositivo retirado. `0x80070057` es `E_INVALIDARG`, demasiado genérico para atribuirlo por sí solo a Arc o a un shader concreto. [Microsoft: códigos DXGI](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/dxgi-error).

4. **No hay evidencia para cambios de FPS o calidad.** No existe una ejecución comparable validada en Arc A750. Por eso este cambio no altera el renderer, los requisitos, la selección de GPU ni los ajustes gráficos.

## Cambios Arc A750

- `launcher/src-tauri/src/report.rs` incluye el resumen de capacidades solo si Native identifica una Intel cuyo nombre contiene `A750`. El formato informa veredicto, driver y las capacidades observadas, o `unknown` si no hubo dispositivo.
- `native/arc-a750-probe.patch` añade diagnóstico al sondeo aislado `native-card` de Darner. Se activa para el identificador DXGI Intel `0x8086:0x56A1` y registra adapter, driver, runtime D3D12, Shader Model, binding/tiled/mesh, Enhanced Barriers, DXR, GPU upload heap/ReBAR, motivos de rechazo y ubicación de una excepción nativa.
- La base sigue siendo Darner `v2026.12.25.01`; el patch incorpora de forma selectiva instrumentación de diagnóstico del sondeo de tarjeta que apareció en `v2026.12.27.01`. No se incorporaron los demás cambios de esa versión.
- Los cambios añaden visibilidad para diagnosticar la compatibilidad. No demuestran que un juego arranque, no reparan un driver y no prometen más FPS. Las demás GPU mantienen su veredicto y no reciben la línea de diagnóstico Arc A750.

## Mitigación para el primer crash de juego

El log de la primera sesión de juego real terminó con una excepción de acceso `0xc0000005` dentro de `igd12um64xeh.dll`, durante `suspect_gpu::draw::State::dispatch`. Justo antes, el registro de memoria mostraba 7,143 MiB usados frente a un presupuesto del dispositivo de 7,080 MiB. Esto relaciona el crash con trabajo de GPU bajo presión de memoria, aunque el log por sí solo no demuestra la causa interna del controlador.

El forwarder de America's Launcher aplica ahora dos valores predeterminados para esta compilación Arc A750: limita el presupuesto de memoria de tarjeta del motor a 6,144 MiB y pone `SUSPECT_RT_PARALLEL_BLAS=0` para usar la ruta de barreras RT sincronizada. Ambos valores se pueden sobreescribir: un `--card-budget` pasado por el launcher conserva prioridad y una variable `SUSPECT_RT_PARALLEL_BLAS` ya definida se respeta. El trazado por hardware sigue habilitado.

Es una mitigación conservadora que requiere una nueva prueba en el mismo juego y escena; no confirma que la presión de VRAM o el modo paralelo fueran, por separado, la causa raíz. Comparar el log de la siguiente sesión, el máximo de VRAM y si vuelve a ocurrir la excepción.

## Matriz de validación

No se ejecutó el juego ni se simularon mediciones. Toda prueba con el launcher y el juego queda pendiente.

| Configuración | Sondeo D3D12 | Arranque frío / compilación | Segundo arranque | FPS / 1% low | VRAM / RAM | Estabilidad / cierre |
| --- | --- | --- | --- | --- | --- | --- |
| Intel Arc A750, 1080p, 16 GB | Pendiente | Pendiente | Pendiente | Pendiente | Pendiente | Pendiente |

Para comparar, conservar el mismo build, escena/guardado, ruta, ajustes y driver; separar primera preparación de siguientes arranques; realizar tres recorridos comparables por variante; registrar modo de caché, FPS promedio, 1% low, P95/P99, picos de VRAM y RAM, presupuesto de VRAM, HRESULT, etapa, shader hash y DRED. Registrar ReBAR antes de la prueba y no mezclar cambios de BIOS con comparaciones de builds.

## Compilación y prueba en Windows

La prueba del resumen puede ejecutarse desde la raíz del repositorio con:

```powershell
cargo test --manifest-path launcher/src-tauri/Cargo.toml --lib report::tests::the_readable_report_scopes_probe_to_intel_arc_a750
```

Para Native, prepara Darner `v2026.12.25.01`, aplica `native/vibration.patch` y `native/identity.patch` con `git am`, aplica `native/arc-a750-probe.patch` con `git apply --unidiff-zero`, y después sigue el resto de pasos de `scripts/build-native.ps1`. El script comprueba que el patch Arc A750 esté aplicado.

El build también requiere Visual Studio/MSVC, la toolchain Rust fijada por el repositorio y una ruta a `D3D12Core.dll` del Agility SDK ya disponible. No se descargó el SDK ni se intentó compilar aquí; Cargo/Rust no está disponible en este entorno. `git diff --check` se usó para validar el formato del cambio.

## Repositorio

- Repositorio: [TheRickboster/Derosa-Intel](https://github.com/TheRickboster/Derosa-Intel). GitHub no permite espacios en el slug; el nombre solicitado “Derosa Intel” queda como `Derosa-Intel`.
- Descripción: “Suspect project copy focused on Intel Arc A750 compatibility diagnostics.”
- Créditos/licencia: DKSus17/Suspect y TrustNo1/Darner, con sus avisos y atribuciones GPL-3.0-or-later. Intel no respalda el proyecto.
