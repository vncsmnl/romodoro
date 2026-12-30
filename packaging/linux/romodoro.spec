# Empacota o binário já compilado; quem chama é build/package-unix.sh.
%global debug_package %{nil}
%global _build_id_links none
%global __os_install_post %{nil}
# xz: todas as distribuições atendidas leem.
%global _binary_payload w6.xzdio

Name:           romodoro
Version:        %{app_version}
Release:        1
Summary:        Clock, stopwatch and Pomodoro timer
License:        MIT
URL:            https://github.com/vncsmnl/romodoro
Packager:       Vinícius Manoel <59481808+vncsmnl@users.noreply.github.com>

# O rpmbuild acha sozinho a glibc e a fontconfig. Estas o app abre em tempo de execução.
# Pelo soname, porque o nome do pacote muda entre Fedora e openSUSE.
Requires:       libxkbcommon.so.0()(64bit)
Requires:       libxkbcommon-x11.so.0()(64bit)
Requires:       libX11.so.6()(64bit)
Requires:       libX11-xcb.so.1()(64bit)
Requires:       libxcb.so.1()(64bit)
Requires:       libXcursor.so.1()(64bit)
Requires:       libXi.so.6()(64bit)
Requires:       libwayland-client.so.0()(64bit)
Recommends:     /usr/bin/notify-send
Recommends:     /usr/bin/paplay
Recommends:     sound-theme-freedesktop

%description
Clock, stopwatch and Pomodoro timer in one compact window that can stay on
top of the others. The interface is in Brazilian Portuguese.

%install
cp -a %{app_root}/. %{buildroot}/

%files
/usr/bin/romodoro
/usr/share/applications/romodoro.desktop
/usr/share/icons/hicolor/512x512/apps/romodoro.png
%dir /usr/share/licenses/romodoro
%license /usr/share/licenses/romodoro/LICENSE
