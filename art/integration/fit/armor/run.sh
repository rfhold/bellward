#!/usr/bin/env bash
# run.sh KEEPER [ids] [group]: tune one Keeper and print the result per item. Without ids: the full order, inner garments first.
cd "$(dirname "$0")"; t(){ bash bl.sh tune.py "$@" 2>&1 | sed 's/np.[a-z]*64(\([0-9.]*\))/\1/g; s/, 1.0, /,1,/g' | grep -E "TUNED|Err|line" | cut -c1-420; }
if [ $# -gt 1 ]; then t "$@"; exit; fi
if [ $1 = ferryman ]; then K=K06,K07 L=L06,L07; else K=K01,K02,K03,K04,K05,K06,K07 L=L01,L02,L03,L04,L05,L06,L07; fi   # the Ferryman's K01-K05 and L01-L05 rows were accepted earlier
t $1 $L; t $1 L06,L07 Waist; t $1 L06,L07 Low; t $1 J01,J06,$K; t $1 J07 Mantle; t $1 N01,N02,N03 Cuff
