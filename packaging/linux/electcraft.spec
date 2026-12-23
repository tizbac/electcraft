Name:           electcraft
Version:        %{_electcraft_version}
Release:        1
Summary:        Editor di schemi elettrici unifilari e multifilari
License:        GPL-3.0-or-later
URL:            https://github.com/tizbac/electcraft
BuildArch:      x86_64
AutoReqProv:    no
Requires:       glibc
Requires:       libgcc

%description
ElectCraft e' un editor di schemi elettrici unifilari e multifilari per
impianti elettrici e quadri, con libreria simboli CEI, calcoli di sezione e
corto circuito, esportazione SVG/PDF/DXF e stampa.

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}
cp -a %{_electcraft_root}/. %{buildroot}/

%files
/usr/bin/electcraft
/usr/bin/electcraft-cli
/usr/share/applications/electcraft.desktop
/usr/share/icons/hicolor/scalable/apps/electcraft.svg
/usr/share/icons/hicolor/256x256/apps/electcraft.png
/usr/share/doc/electcraft/README.md
/usr/share/doc/electcraft/LICENSE
/usr/share/doc/electcraft/examples
