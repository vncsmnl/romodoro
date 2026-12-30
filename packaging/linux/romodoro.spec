# Packages the binary that is already compiled; called by build/package-unix.sh.
%global debug_package %{nil}
%global _build_id_links none
%global __os_install_post %{nil}
# xz: every supported distribution reads it.
%global _binary_payload w6.xzdio

Name:           romodoro
Version:        %{app_version}
Release:        1
Summary:        Clock, stopwatch and Pomodoro timer
License:        MIT
URL:            https://github.com/vncsmnl/romodoro
Packager:       Vinícius Manoel <59481808+vncsmnl@users.noreply.github.com>

# rpmbuild finds glibc and fontconfig on its own. The app opens these at run time.
# By soname, because the package name differs between Fedora and openSUSE.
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
top of the others. In English and Portuguese, following the system language.

%install
cp -a %{app_root}/. %{buildroot}/

%files
/usr/bin/romodoro
/usr/share/applications/romodoro.desktop
/usr/share/icons/hicolor/512x512/apps/romodoro.png
%dir /usr/share/licenses/romodoro
%license /usr/share/licenses/romodoro/LICENSE
