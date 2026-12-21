# Files RSDev (`files-rsdev`)

Gestor de archivos para el escritorio COSMIC, desarrollado como fork independiente de [COSMIC Files](https://github.com/pop-os/cosmic-files). No es un proyecto oficial de System76 ni del equipo de COSMIC.

## Base de partida

- Repositorio upstream: [pop-os/cosmic-files](https://github.com/pop-os/cosmic-files)
- Versión base: `1.12.0` (`master`, commit `6f249f9`)
- Licencia: GPL-3.0-only
- El código original y sus derechos de autor pertenecen a System76 y a los colaboradores de COSMIC Files.

## Funcionalidades incorporadas

- Abrir una carpeta como administrador mediante polkit.
- Barra de direcciones editable, con validación de rutas y permisos.
- Botón para subir un nivel en la barra de navegación y atajo `Alt+Arriba`.
- Entrada fija «Sistema de archivos» (`/`) en el panel lateral, siempre disponible y sin posibilidad de eliminarla por accidente.
- Iconos Eleven integrados en el panel central sin sustituir los iconos del sistema.
- Selector de tema claro/oscuro persistente entre sesiones.
- Aplicación paralela `files-rsdev`, con App ID `com.rsdev.FilesRsdev`, icono, diálogo y binarios propios. No reemplaza ni modifica la instalación de `cosmic-files`.
- Nuevas cadenas de interfaz localizadas en español e inglés.

## Compilación

```sh
git clone git@github.com:Robertosinguri/files-rsdev.git
cd files-rsdev
cargo build --release
./target/release/files-rsdev
```

## Paquete Debian

Descarga el paquete precompilado desde el repositorio:

[files-rsdev_1.12.0_amd64.deb](https://github.com/Robertosinguri/files-rsdev/raw/master/files-rsdev_1.12.0_amd64.deb)

E instálalo sin reemplazar a `cosmic-files`:

```sh
sudo apt install ./files-rsdev_1.12.0_amd64.deb
```

Si ya tienes instalada la misma versión y quieres reinstalarla, añade `--reinstall` al comando anterior.

### Compilar el paquete

En un entorno Debian/Ubuntu con Rust 1.95 y las dependencias de compilación de `debian/control`, ejecuta desde la raíz del proyecto:

```sh
just vendor
VENDOR=0 dpkg-buildpackage -b -us -uc -d
```

El paquete generado queda en el directorio superior.

## Repositorio

[https://github.com/Robertosinguri/files-rsdev](https://github.com/Robertosinguri/files-rsdev)

## Licencia

Este proyecto se distribuye bajo [GPLv3](LICENSE), manteniendo la licencia y la atribución del proyecto original COSMIC Files.
