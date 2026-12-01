#!/usr/bin/env bash

mkdir -p dist/dmg

ditto dist/TypeLit.app dist/dmg/TypeLit.app

ln -s /Applications dist/dmg/Applications

hdiutil create \
    -volname "TypeLit" \
    -srcfolder dist/dmg \
    -ov \
    -format UDZO \
    dist/TypeLit.dmg
