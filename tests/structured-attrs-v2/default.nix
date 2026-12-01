builtins.derivation {
  name = "structured-attrs";
  system = builtins.currentSystem;
  builder = "/bin/sh";
  args = [
    "-c"
    "echo hello"
  ];

  __structuredAttrs = true;

  version = "2.0";
  retries = 3;
  addedAttr = {
    nested = true;
  };
  settings = {
    enable = true;
    ports = [
      80
      443
    ];
  };
  script = ''
    echo "Starting"
    echo "Building v2"
    echo "Done"
  '';
}
