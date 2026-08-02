import os

path = 'src/ui/mod.rs'
with open(path, 'r', encoding='utf-8') as f:
    text = f.read()

# Replace the incorrect transition
bad_str = '''                }
            });
        }

        // ── Right Sidebar panel'''

good_str = '''                        }
                    });
                }
            });
        }

        // ── Right Sidebar panel'''

text = text.replace(bad_str, good_str)
with open(path, 'w', encoding='utf-8') as f:
    f.write(text)
print('Fixed brackets!')
