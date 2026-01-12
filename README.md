# colorre

`colorre` is a command line utility for generating a regexp from a RRGGBB hex string with an accuracy range:

```sh
$ colorre -a2 e0edfe
#?(?:d[e-f]|e[0-2])e[b-f]f[c-f]
```
