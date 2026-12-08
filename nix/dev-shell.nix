{
  mkShell,
  python314,
  rustup,
  stdenv,
  lib,
}:
let
  python = python314;
  pyVersion = "3.14";

  overrides = (builtins.fromTOML (builtins.readFile ../rust-toolchain.toml));
  rustTarget = stdenv.hostPlatform.rust.rustcTarget;
in
mkShell {
  name = "configcrunch";

  RUSTC_VERSION = overrides.toolchain.channel;

  packages =
    ## PYTHON
    [ python ]
    ++ (with python.pkgs; [
      pip
      setuptools
      setuptools-rust
      tox
      pytest
      mypy
      # runtime & test dependencies
      schema
      pyyaml
      types-pyyaml
      # docs & doctests
      sphinx
      sphinx-autobuild
      furo
    ])
    ## RUST
    ++ [ rustup ];

  shellHook = ''
    export PATH=$PATH:''${CARGO_HOME:-~/.cargo}/bin
    export PATH=$PATH:''${RUSTUP_HOME:-~/.rustup}/toolchains/$RUSTC_VERSION-${rustTarget}/bin/

    export LD_LIBRARY_PATH=${lib.makeLibraryPath [ stdenv.cc.cc.lib ]}:$LD_LIBRARY_PATH

    SOURCE_DATE_EPOCH=$(date +%s)
    VENV=.venv

    VENV_SITE=$VENV/${python.sitePackages}

    if test ! -x $VENV/bin/python${pyVersion}; then
      find $VENV/bin -maxdepth 1 -xtype l -delete 2> /dev/null
      python${pyVersion} -m venv $VENV
    fi
    source $VENV/bin/activate

    find $VENV_SITE -maxdepth 1 -xtype l -delete
    ( IFS=:
      for p in $PYTHONPATH; do
        for f in "$p"/*; do
          test -e "$VENV_SITE/$(basename "$f")" || ln -s "$f" "$VENV_SITE/" 2> /dev/null
        done
      done
    )
    export PYTHONPATH=`pwd`/$VENV_SITE/:$PYTHONPATH
  '';
}
