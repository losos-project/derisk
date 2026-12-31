# derisk-tray

The host of the tray in derisk's top bar. Apps that go on in the background
register an icon with it over D-Bus (`StatusNotifierItem`), and it reads
their icon, title and menu (`com.canonical.dbusmenu`), follows what changes,
and tells them of clicks. derisk's session shows them.
