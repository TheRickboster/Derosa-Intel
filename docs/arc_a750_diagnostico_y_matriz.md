# Diagnóstico de compatibilidad: Intel Arc A750

Fecha: 28 de diciembre de 2026

## Resumen

La copia de Suspect está basada en `DKSus17/Suspect` commit `1d1b2ed560bb4c01b2a340a40fea2f405839a1d2`. No se publicaron releases ni se añadieron archivos del juego.

El equipo de referencia observado es Intel Arc A750, driver `32.0.101.9261`, Ryzen 5 5500 y 16 GB de RAM. `dxdiag` informa WDDM 3.2, niveles D3D hasta 12_2, 8,098 MB de memoria dedicada y pantalla 1920×1080 a 120 Hz. El driver supera el umbral de advertencia que el launcher conoce para Intel (`32.0.101.6877`).

Eso no confirma todavía todos los requisitos de Native: `dxdiag` no informa aquí los tiers de resource binding/tiled, Shader Model 6.6 ni Enhanced Barriers. Tampoco pude confirmar si ReBAR está activo. El launcher y Native contienen consultas para esas capacidades, pero no se pudo ejecutar el sondeo del launcher en esta sesión.

## Diagnóstico priorizado

1. **Compatibilidad de Native: probable, pendiente de sondeo completo.** Native es la ruta prevista para Intel. Requiere D3D12 FL 12_0, Shader Model 6.6, binding tier 3, tiled resources tier 2, mesh shaders y Enhanced Barriers. DXR 1.1 es opcional; ReBAR no bloquea el arranque. La comprobación de la tarjeta y las razones de rechazo están en `launcher/src-tauri/src/gpu.rs`; los requisitos publicados están en `docs/COMPATIBILITY.md`.

2. **ReBAR es la primera comprobación de rendimiento.** Intel recomienda tenerlo activo para el rendimiento óptimo de Arc A-series, aunque la GPU funciona sin él. Native puede copiar recursos cuando no dispone de GPU upload heaps. El estado de esta máquina sigue sin verificar. [Intel: Arc A-series y Resizable BAR](https://www.intel.com/content/www/us/en/support/articles/000092416/graphics.html).

3. **Los HRESULT necesitan la etapa y el motivo de retirada.** Microsoft define `0x887A0006` (`DEVICE_HUNG`) como fallo asociado a comandos mal formados; `0x887A0005` (`DEVICE_REMOVED`) requiere obtener el motivo del dispositivo; `0x887A0020` (`DRIVER_INTERNAL_ERROR`) indica que el driver pasó al estado de dispositivo retirado. `0x80070057` es `E_INVALIDARG`, demasiado genérico para atribuirlo por sí solo a Arc o a un shader concreto. [Microsoft: códigos DXGI](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/dxgi-error).

4. **No hay evidencia para un cambio de FPS o calidad.** Native ya limita la compilación concurrente (`crates/darner-gpu/src/compilemem.rs`), vuelve a compilar cuando falla un blob de caché (`crates/darner-gpu/src/pipeline/blobs.rs`) y registra rechazos de root signatures y PSO (`crates/darner-gpu/src/pipeline/host.rs`). El historial de pruebas del proyecto no incluye una ejecución de juego validada en Intel o AMD. Sin datos de A750 comparables, reducir ajustes no demuestra que el driver deje de fallar.

Confianza: alta para los datos de hardware obtenidos; alta para la interpretación general de códigos DXGI; media para compatibilidad hasta capturar los tiers del sondeo; baja para cualquier hipótesis de causa raíz o mejora de FPS.

## Cambio implementado

En `launcher/src-tauri/src/report.rs`, el resumen legible del informe local incluye ahora la GPU candidata de Native, veredicto, driver, feature level, Shader Model, mesh shaders, resource binding, tiled resources, Enhanced Barriers, DXR y GPU upload heap/ReBAR. Si no se pudo crear el dispositivo D3D12, los campos dependientes del dispositivo se muestran como desconocidos.

El cambio hace visible en texto la información que ya estaba en `pc.json`; no altera el motor, las opciones gráficas ni la selección de GPU, y el informe sigue pasando por la sanitización local existente. Se añadió una prueba unitaria para el formato. `git diff --check` pasó. No pude ejecutar la prueba porque `cargo`/Rust no está instalado en este entorno.

## Matriz de validación

No se ejecutó el juego ni se simularon mediciones. La tabla separa la lectura de hardware real de las pruebas que necesitan el juego y su build local.

| Configuración | Arranque frío / compilación | Segundo arranque | FPS / 1% low | VRAM / RAM | Estabilidad / cierres | Estado |
| --- | --- | --- | --- | --- | --- | --- |
| Intel Arc A750, 1080p, 16 GB | Pendiente | Pendiente | Pendiente | Pendiente | Pendiente | Hardware y driver observados; sondeo D3D12 parcial |
| Intel de menor rendimiento o memoria limitada | Pendiente | Pendiente | Pendiente | Pendiente | Pendiente | Sin equipo accesible |
| AMD compatible | Pendiente | Pendiente | Pendiente | Pendiente | Pendiente | Sin equipo accesible |
| NVIDIA compatible | Pendiente | Pendiente | Pendiente | Pendiente | Pendiente | Sin equipo accesible |

Para comparar: conservar el mismo build, escena/guardado, ruta, ajustes y driver; registrar por separado primera preparación y siguientes arranques; hacer al menos tres recorridos comparables por variante; anotar modo de caché, FPS promedio, 1% low, P95/P99, picos de VRAM y RAM, presupuesto de VRAM, HRESULT, etapa, shader hash y DRED. Primero registrar el estado actual de ReBAR, sin mezclar cambios de BIOS con una comparación de builds.

## Compilación y prueba en Windows

La prueba añadida puede ejecutarse desde la raíz del repositorio con:

```powershell
cargo test --manifest-path launcher/src-tauri/Cargo.toml --lib report::tests::the_readable_report_names_native_gpu_capabilities
```

`scripts/build-native.ps1` requiere una copia Darner etiquetada con los parches de Suspect y una ruta existente a `D3D12Core.dll` del Agility SDK. La forma general es:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-native.ps1 `
  -Source <checkout-Darner-etiquetado-con-parches-Suspect> `
  -Version <x.y.z> `
  -D3D12 <ruta-a-un-SDK-D3D12-ya-disponible>
```

No se descargó ese SDK ni se intentó la compilación; el entorno tampoco tiene Cargo. La guía exacta y los requisitos están en `scripts/build-native.ps1` y `docs/BUILDING.md`.

## Repositorio

- **Repositorio privado:** [TheRickboster/Derosa-Intel](https://github.com/TheRickboster/Derosa-Intel). El nombre visible pedido, “Derosa Intel”, se representa como `Derosa-Intel` porque GitHub permite letras ASCII, números, `.`, `-` y `_` en el nombre del repositorio.
- **Descripción:** “Private working copy of DKSus17/Suspect with Intel Arc A750 compatibility diagnostics.”
- **Créditos/licencia:** DKSus17/Suspect y TrustNo1/Darner, con sus avisos y atribuciones GPL-3.0-or-later. Intel no respalda el proyecto.

El repositorio se creó como privado y conserva el origen y los avisos del repositorio. No se publicó una release.
