import os.path

app = defines["app"]  # noqa: F821
files = [app]
symlinks = {"Applications": "/Applications"}
background = defines["background"]  # noqa: F821
format = "UDZO"
window_rect = ((200, 120), (660, 400))
show_status_bar = False
show_toolbar = False
icon_size = 128
icon_locations = {os.path.basename(app): (180, 220), "Applications": (480, 220)}
