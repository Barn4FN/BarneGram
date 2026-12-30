function(barnegram_add_rust target)
    set(src "${CMAKE_CURRENT_FUNCTION_LIST_DIR}")
    set(object "${CMAKE_CURRENT_BINARY_DIR}/barnegram_desktop_core${CMAKE_CXX_OUTPUT_EXTENSION}")
    set(tools "${CMAKE_SOURCE_DIR}/../ThirdParty/rust")
    set(rust_env)
    if(WIN32 AND EXISTS "${tools}/cargo/bin/rustc.exe")
        set(compiler "${tools}/cargo/bin/rustc.exe")
        list(APPEND rust_env "RUSTUP_HOME=${tools}/rustup" "CARGO_HOME=${tools}/cargo")
    else()
        find_program(BARNEGRAM_RUSTC NAMES rustc HINTS "$ENV{HOME}/.cargo/bin" REQUIRED)
        set(compiler "${BARNEGRAM_RUSTC}")
    endif()

    set(flags)
    if(MSVC)
        if(CMAKE_SIZEOF_VOID_P EQUAL 4)
            list(APPEND flags --target=i686-pc-windows-msvc)
        elseif(CMAKE_CXX_COMPILER_ARCHITECTURE_ID STREQUAL "ARM64")
            list(APPEND flags --target=aarch64-pc-windows-msvc)
        else()
            list(APPEND flags --target=x86_64-pc-windows-msvc)
        endif()
    elseif(UNIX)
        list(APPEND flags -Crelocation-model=pic)
    endif()

    # Link just the native object. The upstream tdesktop_rust archive owns libstd.
    add_custom_command(
        OUTPUT "${object}"
        COMMAND "${CMAKE_COMMAND}" -E env ${rust_env} -- "${compiler}"
            --crate-name=barnegram_desktop_core --crate-type=lib --edition=2021
            --emit=obj -Ccodegen-units=1 -Cpanic=abort -Copt-level=2 -Clto=off
            ${flags} "${src}/src/lib.rs" -o "${object}"
        DEPENDS
            "${src}/desktop.cmake" "${src}/barnegram_rust.h" "${src}/src/lib.rs"
            "${src}/src/ayu.rs" "${src}/src/chat_grid.rs" "${src}/src/language.rs"
            "${src}/src/notifications.rs" "${src}/src/recent_posts.rs" "${src}/src/updates.rs"
        COMMENT "Building BarneGram Rust modules for the desktop client"
        VERBATIM)
    set_source_files_properties("${object}" PROPERTIES GENERATED TRUE EXTERNAL_OBJECT TRUE)
    target_sources(${target} PRIVATE "${object}")
    target_include_directories(${target} PRIVATE "${src}")
endfunction()
