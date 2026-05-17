# Packge Manager - CentrexOS

## Purpose:

- unified package manager frontend
- dependency resolver
- metadata abstraction
- backend communication

## Structure:

```text
cxpkg/
├── cli/
├── resolver/
├── metadata/
├── cache/
├── api/
└── plugins/
```

## Example Usage
cxp install nginx
cxp remove firefox
cxp search vscode
cxp update

## Core Command
```sh
cxp install
cxp remove
cxp search
cxp sync
cxp update
cxp upgrade
cxp history
cxp info
```