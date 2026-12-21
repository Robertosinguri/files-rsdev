# Files RSDev (`files-rsdev`)

Files RSDev es un gestor de archivos para **Linux**, escrito en **Rust** con la biblioteca de interfaz **libcosmic/iced** y diseñado visualmente para el entorno de escritorio **COSMIC**. Es un fork independiente de [COSMIC Files](https://github.com/pop-os/cosmic-files) y no es un proyecto oficial de System76 ni del equipo de COSMIC.

## Base de partida

COSMIC es un entorno de escritorio para Linux, no un sistema operativo: proporciona la interfaz gráfica, el panel, las ventanas y las aplicaciones sobre un sistema Linux. COSMIC Files es el administrador de archivos original de ese entorno, y Files RSDev parte de su código con las modificaciones descritas más abajo.

- Repositorio upstream: [pop-os/cosmic-files](https://github.com/pop-os/cosmic-files)
- Versión base: `1.12.0` (`master`, commit `6f249f9`)
- Licencia: GPL-3.0-only
- El código original y sus derechos de autor pertenecen a System76 y a los colaboradores de COSMIC Files.
- El paquete `.deb` incluido es para Linux x86-64 (`amd64`) y requiere glibc 2.35 o superior: corresponde a Debian 12 o posterior, Ubuntu 22.04 o posterior y derivadas compatibles. No es instalable en Debian 11, Ubuntu 20.04 ni en arquitecturas ARM. En otras distribuciones Linux puede compilarse desde el código fuente con las dependencias del proyecto; no es una aplicación para Windows ni macOS.
- La aplicación necesita una sesión gráfica (X11 o Wayland) y, para la función de abrir como administrador, un agente de polkit disponible en el escritorio.
- Aunque la interfaz está diseñada para COSMIC, la aplicación es un programa Linux independiente y puede ejecutarse en otras sesiones gráficas (GNOME, KDE Plasma, Xfce, etc.) con X11 o Wayland; no depende exclusivamente de Wayland ni exige usar la sesión COSMIC.

## Funcionalidades incorporadas

- Abrir una carpeta como administrador mediante polkit.
- Barra de direcciones editable, con validación de rutas y permisos.
- Botón para subir un nivel en la barra de navegación y atajo `Alt+Arriba`.
- Entrada fija «Sistema de archivos» (`/`) en el panel lateral, siempre disponible y sin posibilidad de eliminarla por accidente.
- Iconos Eleven integrados en el panel central sin sustituir los iconos del sistema.
- Selector de tema claro/oscuro persistente entre sesiones.
- Aplicación paralela `files-rsdev`, con App ID `com.rsdev.FilesRsdev`, icono, diálogo y binarios propios. No reemplaza ni modifica la instalación de `cosmic-files`.
- Nuevas cadenas de interfaz localizadas en español e inglés.

## Instalación

Descarga el paquete precompilado desde el repositorio:

[files-rsdev_1.12.0_amd64.deb](https://github.com/Robertosinguri/files-rsdev/raw/master/files-rsdev_1.12.0_amd64.deb)

E instálalo sin reemplazar a `cosmic-files`:

```sh
sudo apt install ./files-rsdev_1.12.0_amd64.deb
```

## Repositorio

[https://github.com/Robertosinguri/files-rsdev](https://github.com/Robertosinguri/files-rsdev)

## Licencia

Este proyecto se distribuye bajo [GPLv3](LICENSE), manteniendo la licencia y la atribución del proyecto original COSMIC Files.
