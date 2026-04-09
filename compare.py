import re

def normalize_line(line, is_file1=True):
    normalized_line = line
    if not is_file1:
        # For the second file, extract the mnemonic part and ignore anything between the mnemonic and "A"
        x1 = line[0:20]
        x2 = line[48:74]
        x3 = line[86:-1]
        normalized_line = x1 + x2 + x3

    # Replace multiple spaces with a single space and strip leading/trailing spaces
    normalized_line = ' '.join(normalized_line.split())

    # Extract everything before the "SP" in both files
    # normalized_line = re.split(r'\sSP', normalized_line)[0]

    return normalized_line


def compare_lines(line1, line2, line_num, start_line) -> tuple[bool, str]:
    normalized_line1 = normalize_line(line1, is_file1=True)
    normalized_line2 = normalize_line(line2, is_file1=False)

    if normalized_line1 != normalized_line2:
        return False,  (f"First difference found at line ({line_num}, {line_num-start_line}):\n"
                        f"File1: {normalized_line1}\nFile2: {normalized_line2}")
    
    return True, ''


def compare_files(file1_path, file2_path) -> str:
    with open(file1_path, 'r') as file1, open(file2_path, 'r') as file2:
        # Skip the first n lines of the first file
        start_line = 0
        while True:
            # The first part of a valid line should be the PC and therefore a hex number and non empty
            line1 = next(file1)
            hex = line1.split(' ')[0]
            try:
                int(hex, 16)
                if hex == '':
                    raise ValueError
            except ValueError:
                start_line += 1
                continue
            
            # If the line is valid, we can compare it to the first line of file 2
            line2 = next(file2)
            result = compare_lines(line1, line2, start_line + 1, start_line)
            if not result[0]: return result[1]
            break        

        # Read both files line by line
        for line_num, (line1, line2) in enumerate(zip(file1, file2), start=start_line + 2):
            result = compare_lines(line1, line2, line_num, start_line)
            if not result[0]: return result[1]

        return "The files are identical"

# Example usage:
file1_path = 'output.txt'
file2_path = 'given_roms/nestest.log'
result = compare_files(file1_path, file2_path)
print(result)
