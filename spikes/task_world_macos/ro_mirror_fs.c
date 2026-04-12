#define FUSE_USE_VERSION 26

#include <errno.h>
#include <fcntl.h>
#include <fuse.h>
#include <limits.h>
#include <dirent.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <unistd.h>

struct mirror_state {
    char backing_root[PATH_MAX];
};

static void build_backing_path(char resolved[PATH_MAX], const char *path) {
    const struct mirror_state *state = fuse_get_context()->private_data;
    if (strcmp(path, "/") == 0) {
        snprintf(resolved, PATH_MAX, "%s", state->backing_root);
    } else {
        snprintf(resolved, PATH_MAX, "%s%s", state->backing_root, path);
    }
}

static int mirror_getattr(const char *path, struct stat *stbuf) {
    char backing_path[PATH_MAX];
    build_backing_path(backing_path, path);
    if (lstat(backing_path, stbuf) == -1) {
        return -errno;
    }
    return 0;
}

static int mirror_open(const char *path, struct fuse_file_info *fi) {
    char backing_path[PATH_MAX];
    build_backing_path(backing_path, path);

    int fd = open(backing_path, O_RDONLY);
    if (fd == -1) {
        return -errno;
    }
    close(fd);

    if ((fi->flags & O_ACCMODE) != O_RDONLY) {
        return -EACCES;
    }
    return 0;
}

static int mirror_read(
    const char *path,
    char *buf,
    size_t size,
    off_t offset,
    struct fuse_file_info *fi
) {
    (void) fi;
    char backing_path[PATH_MAX];
    build_backing_path(backing_path, path);

    int fd = open(backing_path, O_RDONLY);
    if (fd == -1) {
        return -errno;
    }

    ssize_t result = pread(fd, buf, size, offset);
    if (result == -1) {
        result = -errno;
    }
    close(fd);
    return (int) result;
}

static int mirror_readdir(
    const char *path,
    void *buf,
    fuse_fill_dir_t filler,
    off_t offset,
    struct fuse_file_info *fi
) {
    (void) offset;
    (void) fi;

    char backing_path[PATH_MAX];
    build_backing_path(backing_path, path);

    DIR *dir = opendir(backing_path);
    if (dir == NULL) {
        return -errno;
    }

    struct dirent *entry;
    while ((entry = readdir(dir)) != NULL) {
        struct stat st;
        memset(&st, 0, sizeof(st));
        st.st_ino = entry->d_ino;
        st.st_mode = entry->d_type << 12;
        if (filler(buf, entry->d_name, &st, 0) != 0) {
            break;
        }
    }

    closedir(dir);
    return 0;
}

static struct fuse_operations mirror_ops = {
    .getattr = mirror_getattr,
    .open = mirror_open,
    .read = mirror_read,
    .readdir = mirror_readdir,
};

static int validate_directory(const char *path) {
    struct stat st;
    if (stat(path, &st) != 0) {
        fprintf(stderr, "backing root not accessible: %s\n", path);
        return 1;
    }
    if (!S_ISDIR(st.st_mode)) {
        fprintf(stderr, "backing root is not a directory: %s\n", path);
        return 1;
    }
    return 0;
}

int main(int argc, char *argv[]) {
    if (argc < 3) {
        fprintf(stderr, "usage: %s <backing-root> <mountpoint> [fuse-args...]\n", argv[0]);
        return 2;
    }

    if (validate_directory(argv[1]) != 0) {
        return 1;
    }

    struct mirror_state *state = calloc(1, sizeof(struct mirror_state));
    if (state == NULL) {
        perror("calloc");
        return 1;
    }

    if (realpath(argv[1], state->backing_root) == NULL) {
        perror("realpath");
        free(state);
        return 1;
    }

    int fuse_argc = argc - 1;
    char **fuse_argv = calloc((size_t) fuse_argc + 1, sizeof(char *));
    if (fuse_argv == NULL) {
        perror("calloc");
        free(state);
        return 1;
    }

    fuse_argv[0] = argv[0];
    for (int i = 2; i < argc; ++i) {
        fuse_argv[i - 1] = argv[i];
    }
    fuse_argv[fuse_argc] = NULL;

    int result = fuse_main(fuse_argc, fuse_argv, &mirror_ops, state);
    free(fuse_argv);
    free(state);
    return result;
}
