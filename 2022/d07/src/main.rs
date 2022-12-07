use std::collections::HashMap;

enum NodeType<'a> {
    File(&'a str, usize),
    Directory(&'a str),
}

#[derive(Debug)]
struct File {
    name: String,
    size: usize,
}

impl File {
    pub fn new(name: String, size: usize) -> Self {
        File { name, size }
    }
}

#[derive(Debug)]
struct FileSystem {
    files: Vec<File>,
    directories: HashMap<String, FileSystem>,
}

impl FileSystem {
    pub fn new() -> Self {
        FileSystem {
            files: Vec::default(),
            directories: HashMap::default(),
        }
    }

    pub fn add_node(&mut self, path: &Vec<&str>, node: NodeType) {
        let root = FileSystem::find_node(self, path);

        match node {
            NodeType::Directory(name) => {
                root.directories.insert(name.to_string(), FileSystem::new());
            }
            NodeType::File(name, size) => {
                root.files.push(File::new(name.to_string(), size));
            }
        };
    }

    pub fn directory_sizes(&self) -> Vec<usize> {
        let mut directories: Vec<usize> = vec![self.size()];

        for (_dir_name, dir) in self.directories.iter() {
            directories.append(&mut dir.directory_sizes());
        }

        directories
    }

    fn size(&self) -> usize {
        let direct_size: usize = self.files.iter().map(|f| f.size).sum();

        let recursive_size: usize = self
            .directories
            .values()
            .map(|directory| directory.size())
            .sum();

        direct_size + recursive_size
    }

    fn find_node<'a>(fs: &'a mut FileSystem, path: &'a Vec<&'a str>) -> &'a mut FileSystem {
        let mut local_root = fs;

        for dir in path {
            local_root = local_root.directories.get_mut(*dir).unwrap();
        }

        local_root
    }
}

fn build_file_system(file: &str) -> FileSystem {
    let mut root = FileSystem::new();
    let mut cwd: Vec<&str> = Vec::default();

    for line in file.lines() {
        if line.starts_with("$") {
            if line.starts_with("$ cd") {
                let arg = &line[5..];

                match arg {
                    "/" => {
                        cwd.clear();
                    }
                    ".." => {
                        cwd.pop();
                    }
                    _ => {
                        cwd.push(arg);
                    }
                }
            }
        } else {
            root.add_node(
                &cwd,
                match line.starts_with("dir") {
                    true => NodeType::Directory(&line[4..]),
                    false => {
                        let (size, name) = line.split_once(" ").unwrap();

                        NodeType::File(name, size.parse().unwrap())
                    }
                },
            );
        }
    }

    root
}

fn part_one(file: &str) -> usize {
    build_file_system(file)
        .directory_sizes()
        .iter()
        .filter(|&&size| size <= 100000)
        .sum()
}

fn part_two(file: &str) -> usize {
    let total_disk_space = 70000000;
    let minimum_disk_space = 30000000;

    let file_system = build_file_system(file);

    let used_disk_space = file_system.size();
    let available_disk_space = total_disk_space - used_disk_space;
    let space_to_free = minimum_disk_space - available_disk_space;

    let mut dirs = file_system.directory_sizes();

    dirs.sort();

    dirs.into_iter()
        .find(|&size| size >= space_to_free)
        .unwrap()
}

fn main() {
    let input = include_str!("../resources/input");

    println!("Part one answer: {:?}", part_one(&input));
    println!("Part two answer: {:?}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = include_str!("../resources/example");
        assert_eq!(part_one(&input), 95437);
    }

    #[test]
    fn test_part_two() {
        let input = include_str!("../resources/example");
        assert_eq!(part_two(&input), 24933642);
    }
}
