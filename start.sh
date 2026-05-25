set -e

bios_img="$(find target/debug/build -type f -name bios.img -print0 | xargs -0 ls -t | head -n 1)"
if [ -z "$bios_img" ]; then
  echo "bios.img not found. Run: cargo run -p os"
  exit 1
fi

qemu-system-x86_64 -drive format=raw,file="$bios_img" -vga std
