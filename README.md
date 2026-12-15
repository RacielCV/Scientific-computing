# SCIENTIFIC COMPUTING

Hi, I'am a studying Sciences o Physics and Mathematics at [fismat](https://www.fismat.umich.mx/src/) and I wanted to share my notes about numerical methods for anyone who needs more time and explanation to understand the topics like me.

I do NOT like python and I wanted to practice rust at the same time as doing the notes so I kind of did a Numpy-like library with rust. I used that library to show some concepts in the jupyter-notebooks so I implemented a rust kernel in jupyter using Cargo:

```text
cargo install evcxr_jupyter

evcxr_jupyter --install
```

I also used Typst instead of latex because after doing chap_1 I was tired of typing so much and I tought it could be cool but to use typst an rust in the same notebook I had to use multiple kernels at the same time so I added SoS with uv(pip) so I can even use python an rust at the same notebook:

```text
uv pip install --python ~/.local/share/uv/tools/jupyterlab/bin/python \
  "sos==0.25.2" \
  "sos-notebook==0.24.7" \
  "jupyterlab-sos==0.11.0"

~/.local/share/uv/tools/jupyterlab/bin/python -m sos_notebook.install

cargo install --git https://github.com/ParaN3xus/jupytypst --rev fcf88527 jupytypst

jupytypst install --user --replace
```

That should be it so you can cahnge and see my notebooks but if you want to have my exact same jupyter I use:

```text
uv pip install --python ~/.local/share/uv/tools/jupyterlab/bin/python \
  "jupyterlab-unfold==0.3.4" \
  "catppuccin-jupyterlab==0.2.5" \
  "transient-display-data==0.4.4" \
```

At the time for the library I'm just using the std library an this is the tree:
```text
├── lib.rs
├── linear_systems
│   ├── gauss_transformation.rs
│   ├── mod.rs
│   └── solve
│       ├── mod.rs
│       └── triangular_system.rs
├── main.rs
├── matrix
│   ├── ask
│   │   ├── is_lower_triangular.rs
│   │   ├── is_upper_triangular.rs
│   │   └── mod.rs
│   ├── create
│   │   ├── full_of.rs
│   │   ├── identity.rs
│   │   └── mod.rs
│   ├── find
│   │   ├── column.rs
│   │   ├── largest_element_by_length.rs
│   │   ├── largest_element.rs
│   │   ├── mod.rs
│   │   ├── row.rs
│   │   └── transposed.rs
│   ├── mod.rs
│   ├── norm.rs
│   ├── product.rs
│   ├── substraction.rs
│   ├── sum.rs
│   └── transform
│       ├── all_negative.rs
│       ├── all_positive.rs
│       └── mod.rs
├── print
│   ├── dot_product.rs
│   ├── matrices.rs
│   ├── mod.rs
│   └── row_string_column.rs
└── vector
    ├── dot_product.rs
    ├── find
    │   ├── largest_element_by_length.rs
    │   ├── largest_element.rs
    │   ├── mod.rs
    │   └── transposed.rs
    ├── full_of.rs
    ├── mod.rs
    ├── norm.rs
    └── transform
        ├── all_negative.rs
        ├── all_positive.rs
        ├── mod.rs
        └── opposite_singn.rs
```
