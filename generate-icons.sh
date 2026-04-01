#!/bin/bash

# Generate icons for Nous Chat
# This script requires ImageMagick (imagemagick)

ICON_DIR="src-tauri/icons"

# Create icons directory
mkdir -p "$ICON_DIR"

# Create a simple colored icon using ImageMagick
# You can replace this with your own logo

echo "Generating icons..."

# Function to create a colored square with rounded corners
create_icon() {
    local size=$1
    local output=$2
    
    convert -size "${size}x${size}" xc:"#3B82F6" \
        -fill white \
        -gravity center \
        -pointsize $((size / 4)) \
        -annotate +0+0 "N" \
        -background transparent \
        -flatten \
        "$output"
}

# Generate PNG icons
create_icon 32 "$ICON_DIR/32x32.png"
create_icon 128 "$ICON_DIR/128x128.png"
create_icon 256 "$ICON_DIR/128x128@2x.png"
create_icon 512 "$ICON_DIR/icon.png"

# Generate .icns for macOS (requires iconutil)
if [[ "$OSTYPE" == "darwin"* ]]; then
    echo "Generating macOS icon (.icns)..."
    mkdir -p "$ICON_DIR/icon.iconset"
    
    # Create different sizes for macOS
    for size in 16 32 64 128 256 512; do
        sips -z $size $size "$ICON_DIR/icon.png" --out "$ICON_DIR/icon.iconset/icon_${size}x${size}.png" 2>/dev/null || \
        convert "$ICON_DIR/icon.png" -resize "${size}x${size}" "$ICON_DIR/icon.iconset/icon_${size}x${size}.png"
        
        # Create @2x versions
        if [ $size -lt 512 ]; then
            sips -z $((size*2)) $((size*2)) "$ICON_DIR/icon.png" --out "$ICON_DIR/icon.iconset/icon_${size}x${size}@2x.png" 2>/dev/null || \
            convert "$ICON_DIR/icon.png" -resize "$((size*2))x$((size*2))" "$ICON_DIR/icon.iconset/icon_${size}x${size}@2x.png"
        fi
    done
    
    iconutil -c icns "$ICON_DIR/icon.iconset" -o "$ICON_DIR/icon.icns"
    rm -rf "$ICON_DIR/icon.iconset"
fi

# Generate .ico for Windows
echo "Generating Windows icon (.ico)..."
convert "$ICON_DIR/icon.png" -define icon:auto-resize=256,128,64,48,32,16 "$ICON_DIR/icon.ico"

echo "Icons generated successfully!"
echo ""
echo "Note: These are placeholder icons. Replace them with your actual logo:"
echo "  - $ICON_DIR/icon.png (512x512)"
echo "  - $ICON_DIR/32x32.png (32x32)"
echo "  - $ICON_DIR/128x128.png (128x128)"
echo "  - $ICON_DIR/128x128@2x.png (256x256)"
echo "  - $ICON_DIR/icon.icns (macOS)"
echo "  - $ICON_DIR/icon.ico (Windows)"
