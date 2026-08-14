**Generate color QR-Codes with the Nym logo for Nym addresses and NYM wallet addresses.**

```
$ ./nymqr -h
Nym QR-Code (c) 2026 Ch1ffr3punk

Usage: nymqr [OPTIONS] --data <DATA> --logo <LOGO> --output <OUTPUT> --mode <MODE>

Options:
  -d, --data <DATA>
  -l, --logo <LOGO>
  -o, --output <OUTPUT>
  -m, --mode <MODE>                [possible values: community, team]
  -e, --ecc <ECC>                  [default: H]
  -s, --scale <SCALE>              [default: 6]
      --outer-frame <OUTER_FRAME>  [default: 5]
      --inner-frame <INNER_FRAME>  [default: 5]
  -h, --help                       Print help
  -V, --version                    Print Version
```
**Example of my NYM wallet address:**
```
$ ./nymqr --data <wallet-address> --logo nym-community.png -m community -o nym-wallet.png
```
![NymQR](img/1.png)

**Example of my NymX Mail address:**
```
$ ./nymqr --data <Nym address> --logo nym-community.png -m community -o nym-address.png
```
![NymQR](img/2.png)

Please note: Mode team is reserved for Nym team members and produces the official green Nym color, while mode community is reserved for the Nym community and produces the official purple Nym color.



 
