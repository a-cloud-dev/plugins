# Synthetic FigCraft import fixture

The Northstar sign-in frame, greeting, vector and button instance are handcrafted test data, not extracted from any Figma account or customer file.

`northstar.fig` was produced with the FigCraft CLI 0.21.0:

```sh
figcraft-cli convert northstar-rest.json /tmp/northstar.figcraft
figcraft-cli convert --strict /tmp/northstar.figcraft northstar.fig
```

This checks import handling for a known-compatible file. It does not imply parity with all Figma capabilities or files.
