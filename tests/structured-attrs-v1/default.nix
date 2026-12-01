builtins.derivation {
  name = "structured-attrs";
  system = builtins.currentSystem;
  builder = "/bin/sh";
  args = [
    "-c"
    "echo hello"
  ];

  __structuredAttrs = true;

  version = "1.0";
  retries = "3";
  removedAttr = "gone in v2";
  settings = {
    enable = true;
    ports = [ 80 ];
  };
  script = ''
    echo "Starting"
    echo "Building v1"
    echo "Done"
  '';
}
