# Packge Manager - CentrexOS

## Purpose:

- unified package manager frontend
- dependency resolver
- metadata abstraction
- backend communication

## Structure:

cxpkg/
├── cli/
├── resolver/
├── metadata/
├── cache/
├── api/
└── plugins/

## Example Usage
cxp install nginx
cxp remove firefox
cxp search vscode
cxp update