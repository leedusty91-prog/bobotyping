from PIL import Image
import os

def remove_background(img):
    img = img.convert("RGBA")
    datas = img.getdata()
    
    # 假设左上角第一个像素是背景色
    bg_color = datas[0]
    
    # 如果背景色已经是透明的，直接返回
    if bg_color[3] < 10:
        return img
        
    new_data = []
    for item in datas:
        # 如果颜色与背景色非常接近，将其设为透明
        if abs(item[0] - bg_color[0]) < 30 and abs(item[1] - bg_color[1]) < 30 and abs(item[2] - bg_color[2]) < 30:
            new_data.append((255, 255, 255, 0))
        else:
            new_data.append(item)
    
    img.putdata(new_data)
    return img

def split_sprite_sheet(input_path, output_dir):
    img = Image.open(input_path)
    img = remove_background(img)
    width, height = img.size
    
    # 尝试横向分割
    parts = []
    p_width = width // 3
    for i in range(3):
        left = i * p_width
        right = (i + 1) * p_width
        part = img.crop((left, 0, right, height))
        bbox = part.getbbox()
        if bbox:
            trimmed = part.crop(bbox)
            parts.append(trimmed)
    
    if len(parts) == 3:
        parts[0].save(os.path.join(output_dir, "bobo_body.png"))
        parts[1].save(os.path.join(output_dir, "bobo_paw_up.png"))
        parts[2].save(os.path.join(output_dir, "bobo_paw_down.png"))
        print("Successfully split horizontally.")
        return

    # 如果横向失败，尝试纵向分割
    parts = []
    p_height = height // 3
    for i in range(3):
        top = i * p_height
        bottom = (i + 1) * p_height
        part = img.crop((0, top, width, bottom))
        bbox = part.getbbox()
        if bbox:
            trimmed = part.crop(bbox)
            parts.append(trimmed)
            
    if len(parts) == 3:
        parts[0].save(os.path.join(output_dir, "bobo_body.png"))
        parts[1].save(os.path.join(output_dir, "bobo_paw_up.png"))
        parts[2].save(os.path.join(output_dir, "bobo_paw_down.png"))
        print("Successfully split vertically.")
    else:
        # 如果都失败了，可能是田字格排列或其他
        print(f"Failed to auto-split into 3. Found {len(parts)} segments.")

if __name__ == "__main__":
    split_sprite_sheet("public/Gemini_Generated_Image_4i51m14i51m14i51.png", "public")
