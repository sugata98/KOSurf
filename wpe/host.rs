// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Sugata Roy. ARMv7 Linux port, adapted with C2Rust.
#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![allow(
    static_mut_refs,
    unused_variables,
    unused_parens,
    non_upper_case_globals,
    unused_unsafe,
    unnecessary_transmutes
)]
pub enum _GBytes {}
pub enum _GData {}
pub enum __dirstream {}
pub enum _GMainContext {}
pub enum _GMainLoop {}
pub enum _GSourcePrivate {}
pub enum _GUri {}
pub enum _GAsyncResult {}
pub enum _GCancellablePrivate {}
pub enum _WebKitBackForwardListItem {}
pub enum _WebKitBackForwardList {}
pub enum _WebKitCookieManager {}
pub enum _WebKitURIRequest {}
pub enum _WebKitURIResponse {}
pub enum _WebKitWebViewPrivate {}
pub enum _WebKitFeature {}
pub enum _WebKitFeatureList {}
pub enum _WebKitMemoryPressureSettings {}
pub enum _WebKitNavigationAction {}
pub enum _WebKitWebsiteData {}
pub enum _WebKitWebsiteDataManager {}
pub enum _WebKitNetworkSession {}
pub enum _WebKitSettings {}
pub enum _WebKitUserScript {}
pub enum _WebKitUserContentFilter {}
pub enum _WebKitUserContentFilterStore {}
pub enum _JSCValue {}
pub enum _JSCContext {}
pub enum _WebKitUserContentManager {}
pub enum _WebKitScriptMessageReply {}
pub enum _WebKitWebContext {}
pub enum _WebKitWebResource {}
pub enum wpe_view_backend {}
pub enum _WebKitWebViewBackend {}
pub enum _IO_wide_data {}
pub enum _IO_codecvt {}
pub enum _IO_marker {}
pub enum wpe_fdo_shm_exported_buffer {}
pub enum wl_client {}
pub enum wpe_view_backend_exportable_fdo {}
pub enum FT_LibraryRec_ {}
pub enum FT_DriverRec_ {}
pub enum FT_Face_InternalRec_ {}
pub enum FT_Size_InternalRec_ {}
pub enum FT_Slot_InternalRec_ {}
pub enum FT_SubGlyphRec_ {}
pub enum Browser {}
pub enum Controls {}

extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(__s: *mut ::core::ffi::c_void, __c: i32, __n: size_t) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> i32;
    fn strcmp(__s1: *const std::ffi::c_char, __s2: *const std::ffi::c_char) -> i32;
    fn strncmp(__s1: *const std::ffi::c_char, __s2: *const std::ffi::c_char, __n: size_t) -> i32;
    fn strchr(__s: *const std::ffi::c_char, __c: i32) -> *mut std::ffi::c_char;
    fn strcspn(__s: *const std::ffi::c_char, __reject: *const std::ffi::c_char) -> u32;
    fn strpbrk(
        __s: *const std::ffi::c_char,
        __accept: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char;
    fn strstr(
        __haystack: *const std::ffi::c_char,
        __needle: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char;
    fn strlen(__s: *const std::ffi::c_char) -> size_t;
    fn g_ptr_array_new_with_free_func(element_free_func: GDestroyNotify) -> *mut GPtrArray;
    fn g_ptr_array_remove_index(array: *mut GPtrArray, index_: guint) -> gpointer;
    fn g_ptr_array_add(array: *mut GPtrArray, data: gpointer);
    fn atoi(__nptr: *const std::ffi::c_char) -> i32;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: i32) -> !;
    fn getenv(__name: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    fn setenv(
        __name: *const std::ffi::c_char,
        __value: *const std::ffi::c_char,
        __replace: i32,
    ) -> i32;
    fn abs(__x: i32) -> i32;
    fn kill(__pid: __pid_t, __sig: i32) -> i32;
    fn g_bytes_new_static(data: gconstpointer, size: gsize) -> *mut GBytes;
    fn closedir(__dirp: *mut DIR) -> i32;
    fn opendir(__name: *const std::ffi::c_char) -> *mut DIR;
    fn readdir(__dirp: *mut DIR) -> *mut dirent;
    fn g_file_get_contents(
        filename: *const gchar,
        contents: *mut *mut gchar,
        length: *mut gsize,
        error: *mut *mut GError,
    ) -> gboolean;
    fn g_file_set_contents(
        filename: *const gchar,
        contents: *const gchar,
        length: gssize,
        error: *mut *mut GError,
    ) -> gboolean;
    fn g_file_set_contents_full(
        filename: *const gchar,
        contents: *const gchar,
        length: gssize,
        flags: GFileSetContentsFlags,
        mode: i32,
        error: *mut *mut GError,
    ) -> gboolean;
    fn g_build_filename(first_element: *const gchar, ...) -> *mut gchar;
    fn g_mkdir_with_parents(pathname: *const gchar, mode: gint) -> gint;
    fn g_free(mem: gpointer);
    fn g_free_sized(mem: gpointer, size: size_t);
    fn g_malloc(n_bytes: gsize) -> gpointer;
    fn g_malloc0(n_bytes: gsize) -> gpointer;
    fn g_list_free(list: *mut GList);
    fn g_list_free_full(list: *mut GList, free_func: GDestroyNotify);
    fn g_list_prepend(list: *mut GList, data: gpointer) -> *mut GList;
    fn g_main_context_find_source_by_id(
        context: *mut GMainContext,
        source_id: guint,
    ) -> *mut GSource;
    fn g_main_loop_new(context: *mut GMainContext, is_running: gboolean) -> *mut GMainLoop;
    fn g_main_loop_run(loop_1: *mut GMainLoop);
    fn g_main_loop_quit(loop_1: *mut GMainLoop);
    fn g_main_loop_unref(loop_1: *mut GMainLoop);
    fn g_source_set_ready_time(source: *mut GSource, ready_time: gint64);
    fn g_source_get_ready_time(source: *mut GSource) -> gint64;
    fn g_get_monotonic_time() -> gint64;
    fn g_source_remove(tag: guint) -> gboolean;
    fn g_timeout_add(interval: guint, function: GSourceFunc, data: gpointer) -> guint;
    fn g_timeout_add_seconds(interval: guint, function: GSourceFunc, data: gpointer) -> guint;
    fn g_idle_add(function: GSourceFunc, data: gpointer) -> guint;
    static g_utf8_skip: *const gchar;
    fn g_utf8_get_char(p: *const gchar) -> gunichar;
    fn g_str_has_suffix(str: *const gchar, suffix: *const gchar) -> gboolean;
    fn g_str_has_prefix(str: *const gchar, prefix: *const gchar) -> gboolean;
    fn g_strchug(string: *mut gchar) -> *mut gchar;
    fn g_strchomp(string: *mut gchar) -> *mut gchar;
    fn g_ascii_strcasecmp(s1: *const gchar, s2: *const gchar) -> gint;
    fn g_ascii_strdown(str: *const gchar, len: gssize) -> *mut gchar;
    fn g_strdup(str: *const gchar) -> *mut gchar;
    fn g_strdup_printf(format: *const gchar, ...) -> *mut gchar;
    fn g_strndup(str: *const gchar, n: gsize) -> *mut gchar;
    fn g_strnfill(length: gsize, fill_char: gchar) -> *mut gchar;
    fn g_strsplit(
        string: *const gchar,
        delimiter: *const gchar,
        max_tokens: gint,
    ) -> *mut *mut gchar;
    fn g_strv_length(str_array: *mut *mut gchar) -> guint;
    fn g_log(log_domain: *const gchar, log_level: GLogLevelFlags, format: *const gchar, ...);
    fn g_print(format: *const gchar, ...);
    fn g_regex_match_simple(
        pattern: *const gchar,
        string: *const gchar,
        compile_options: GRegexCompileFlags,
        match_options: GRegexMatchFlags,
    ) -> gboolean;
    fn g_regex_split_simple(
        pattern: *const gchar,
        string: *const gchar,
        compile_options: GRegexCompileFlags,
        match_options: GRegexMatchFlags,
    ) -> *mut *mut gchar;
    fn g_strcmp0(str1: *const std::ffi::c_char, str2: *const std::ffi::c_char) -> i32;
    fn g_uri_unref(uri: *mut GUri);
    fn g_uri_is_valid(
        uri_string: *const gchar,
        flags: GUriFlags,
        error: *mut *mut GError,
    ) -> gboolean;
    fn g_uri_parse(
        uri_string: *const gchar,
        flags: GUriFlags,
        error: *mut *mut GError,
    ) -> *mut GUri;
    fn g_uri_to_string_partial(uri: *mut GUri, flags: GUriHideFlags) -> *mut std::ffi::c_char;
    fn g_uri_get_scheme(uri: *mut GUri) -> *const gchar;
    fn g_uri_get_userinfo(uri: *mut GUri) -> *const gchar;
    fn g_uri_get_host(uri: *mut GUri) -> *const gchar;
    fn g_uri_get_port(uri: *mut GUri) -> gint;
    fn g_uri_get_path(uri: *mut GUri) -> *const gchar;
    fn g_uri_get_query(uri: *mut GUri) -> *const gchar;
    fn g_uri_get_fragment(uri: *mut GUri) -> *const gchar;
    fn g_uri_unescape_string(
        escaped_string: *const std::ffi::c_char,
        illegal_characters: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char;
    fn g_uri_escape_string(
        unescaped: *const std::ffi::c_char,
        reserved_chars_allowed: *const std::ffi::c_char,
        allow_utf8: gboolean,
    ) -> *mut std::ffi::c_char;
    fn g_uuid_string_is_valid(str: *const gchar) -> gboolean;
    fn g_signal_connect_data(
        instance: gpointer,
        detailed_signal: *const gchar,
        c_handler: GCallback,
        data: gpointer,
        destroy_data: GClosureNotify,
        connect_flags: GConnectFlags,
    ) -> gulong;
    fn g_object_new(object_type: GType, first_property_name: *const gchar, ...) -> gpointer;
    fn g_object_ref(object: gpointer) -> gpointer;
    fn g_object_unref(object: gpointer);
    fn g_object_set_data_full(
        object: *mut GObject,
        key: *const gchar,
        data: gpointer,
        destroy: GDestroyNotify,
    );
    fn close(__fd: i32) -> i32;
    fn read(__fd: i32, __buf: *mut ::core::ffi::c_void, __nbytes: size_t) -> ssize_t;
    fn getpid() -> __pid_t;
    fn webkit_back_forward_list_item_get_uri(
        list_item: *mut WebKitBackForwardListItem,
    ) -> *const gchar;
    fn webkit_back_forward_list_get_back_item(
        back_forward_list: *mut WebKitBackForwardList,
    ) -> *mut WebKitBackForwardListItem;
    fn webkit_back_forward_list_get_forward_item(
        back_forward_list: *mut WebKitBackForwardList,
    ) -> *mut WebKitBackForwardListItem;
    fn webkit_cookie_manager_set_persistent_storage(
        cookie_manager: *mut WebKitCookieManager,
        filename: *const gchar,
        storage: WebKitCookiePersistentStorage,
    );
    fn webkit_cookie_manager_set_accept_policy(
        cookie_manager: *mut WebKitCookieManager,
        policy: WebKitCookieAcceptPolicy,
    );
    fn webkit_uri_request_get_uri(request: *mut WebKitURIRequest) -> *const gchar;
    fn webkit_uri_response_get_status_code(response: *mut WebKitURIResponse) -> guint;
    fn webkit_feature_get_identifier(feature: *mut WebKitFeature) -> *const std::ffi::c_char;
    fn webkit_feature_list_unref(feature_list: *mut WebKitFeatureList);
    fn webkit_feature_list_get_length(feature_list: *mut WebKitFeatureList) -> gsize;
    fn webkit_feature_list_get(
        feature_list: *mut WebKitFeatureList,
        index: gsize,
    ) -> *mut WebKitFeature;
    fn webkit_memory_pressure_settings_new() -> *mut WebKitMemoryPressureSettings;
    fn webkit_memory_pressure_settings_free(settings: *mut WebKitMemoryPressureSettings);
    fn webkit_memory_pressure_settings_set_memory_limit(
        settings: *mut WebKitMemoryPressureSettings,
        memory_limit: guint,
    );
    fn webkit_memory_pressure_settings_set_conservative_threshold(
        settings: *mut WebKitMemoryPressureSettings,
        value: gdouble,
    );
    fn webkit_memory_pressure_settings_set_strict_threshold(
        settings: *mut WebKitMemoryPressureSettings,
        value: gdouble,
    );
    fn webkit_navigation_action_get_request(
        navigation: *mut WebKitNavigationAction,
    ) -> *mut WebKitURIRequest;
    fn webkit_website_data_unref(website_data: *mut WebKitWebsiteData);
    fn webkit_website_data_get_name(
        website_data: *mut WebKitWebsiteData,
    ) -> *const std::ffi::c_char;
    fn webkit_website_data_manager_fetch(
        manager: *mut WebKitWebsiteDataManager,
        types: WebKitWebsiteDataTypes,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: gpointer,
    );
    fn webkit_website_data_manager_fetch_finish(
        manager: *mut WebKitWebsiteDataManager,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> *mut GList;
    fn webkit_website_data_manager_remove(
        manager: *mut WebKitWebsiteDataManager,
        types: WebKitWebsiteDataTypes,
        website_data: *mut GList,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: gpointer,
    );
    fn webkit_website_data_manager_remove_finish(
        manager: *mut WebKitWebsiteDataManager,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> gboolean;
    fn webkit_website_data_manager_clear(
        manager: *mut WebKitWebsiteDataManager,
        types: WebKitWebsiteDataTypes,
        timespan: GTimeSpan,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: gpointer,
    );
    fn webkit_website_data_manager_clear_finish(
        manager: *mut WebKitWebsiteDataManager,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> gboolean;
    fn webkit_network_session_new(
        data_directory: *const std::ffi::c_char,
        cache_directory: *const std::ffi::c_char,
    ) -> *mut WebKitNetworkSession;
    fn webkit_network_session_get_website_data_manager(
        session_0: *mut WebKitNetworkSession,
    ) -> *mut WebKitWebsiteDataManager;
    fn webkit_network_session_get_cookie_manager(
        session_0: *mut WebKitNetworkSession,
    ) -> *mut WebKitCookieManager;
    fn webkit_network_session_set_memory_pressure_settings(
        settings: *mut WebKitMemoryPressureSettings,
    );
    fn webkit_settings_new() -> *mut WebKitSettings;
    fn webkit_settings_set_enable_page_cache(settings: *mut WebKitSettings, enabled: gboolean);
    fn webkit_settings_set_enable_smooth_scrolling(
        settings: *mut WebKitSettings,
        enabled: gboolean,
    );
    fn webkit_settings_set_enable_write_console_messages_to_stdout(
        settings: *mut WebKitSettings,
        enabled: gboolean,
    );
    fn webkit_settings_set_feature_enabled(
        settings: *mut WebKitSettings,
        feature: *mut WebKitFeature,
        enabled: gboolean,
    );
    fn webkit_settings_get_feature_enabled(
        settings: *mut WebKitSettings,
        feature: *mut WebKitFeature,
    ) -> gboolean;
    fn webkit_settings_get_all_features() -> *mut WebKitFeatureList;
    fn webkit_user_script_unref(user_script: *mut WebKitUserScript);
    fn webkit_user_script_new_for_world(
        source: *const gchar,
        injected_frames: WebKitUserContentInjectedFrames,
        injection_time: WebKitUserScriptInjectionTime,
        world_name: *const gchar,
        allow_list: *const *const gchar,
        block_list: *const *const gchar,
    ) -> *mut WebKitUserScript;
    fn webkit_user_content_filter_unref(user_content_filter: *mut WebKitUserContentFilter);
    fn webkit_user_content_filter_store_new(
        storage_path: *const gchar,
    ) -> *mut WebKitUserContentFilterStore;
    fn webkit_user_content_filter_store_save(
        store: *mut WebKitUserContentFilterStore,
        identifier: *const gchar,
        source: *mut GBytes,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: gpointer,
    );
    fn webkit_user_content_filter_store_load(
        store: *mut WebKitUserContentFilterStore,
        identifier: *const gchar,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: gpointer,
    );
    fn webkit_user_content_filter_store_load_finish(
        store: *mut WebKitUserContentFilterStore,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> *mut WebKitUserContentFilter;
    fn webkit_user_content_manager_remove_filter(
        manager: *mut WebKitUserContentManager,
        filter: *mut WebKitUserContentFilter,
    );
    fn kosurf_block_rules() -> *const std::ffi::c_char;
    fn kosurf_block_rules_id() -> *const std::ffi::c_char;
    fn kosurf_page_limit_mib() -> u32;
    fn webkit_user_content_filter_store_save_finish(
        store: *mut WebKitUserContentFilterStore,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> *mut WebKitUserContentFilter;
    fn jsc_value_new_boolean(context: *mut JSCContext, value: gboolean) -> *mut JSCValue;
    fn jsc_value_is_boolean(value: *mut JSCValue) -> gboolean;
    fn jsc_value_to_boolean(value: *mut JSCValue) -> gboolean;
    fn jsc_value_new_string(
        context: *mut JSCContext,
        string: *const std::ffi::c_char,
    ) -> *mut JSCValue;
    fn jsc_value_to_string(value: *mut JSCValue) -> *mut std::ffi::c_char;
    fn jsc_context_new() -> *mut JSCContext;
    fn webkit_user_content_manager_new() -> *mut WebKitUserContentManager;
    fn webkit_user_content_manager_register_script_message_handler_with_reply(
        manager: *mut WebKitUserContentManager,
        name: *const std::ffi::c_char,
        world_name: *const std::ffi::c_char,
    ) -> gboolean;
    fn webkit_user_content_manager_add_script(
        manager: *mut WebKitUserContentManager,
        script: *mut WebKitUserScript,
    );
    fn webkit_user_content_manager_remove_script(
        manager: *mut WebKitUserContentManager,
        script: *mut WebKitUserScript,
    );
    fn webkit_user_content_manager_add_filter(
        manager: *mut WebKitUserContentManager,
        filter: *mut WebKitUserContentFilter,
    );
    fn webkit_script_message_reply_ref(
        script_message_reply: *mut WebKitScriptMessageReply,
    ) -> *mut WebKitScriptMessageReply;
    fn webkit_script_message_reply_unref(script_message_reply: *mut WebKitScriptMessageReply);
    fn webkit_script_message_reply_return_value(
        script_message_reply: *mut WebKitScriptMessageReply,
        reply_value: *mut JSCValue,
    );
    fn webkit_script_message_reply_return_error_message(
        script_message_reply: *mut WebKitScriptMessageReply,
        error_message: *const std::ffi::c_char,
    );
    fn webkit_web_context_get_type() -> GType;
    fn webkit_web_context_set_cache_model(
        context: *mut WebKitWebContext,
        cache_model: WebKitCacheModel,
    );
    fn webkit_web_resource_get_uri(resource: *mut WebKitWebResource) -> *const gchar;
    fn webkit_web_resource_get_response(resource: *mut WebKitWebResource)
        -> *mut WebKitURIResponse;
    fn wpe_loader_init(impl_library_name: *const std::ffi::c_char) -> bool;
    fn wpe_view_backend_dispatch_set_size(_: *mut wpe_view_backend, _: uint32_t, _: uint32_t);
    fn wpe_view_backend_add_activity_state(_: *mut wpe_view_backend, _: uint32_t);
    fn wpe_view_backend_dispatch_set_device_scale_factor(
        _: *mut wpe_view_backend,
        _: ::core::ffi::c_float,
    );
    fn wpe_view_backend_dispatch_keyboard_event(
        _: *mut wpe_view_backend,
        _: *mut wpe_input_keyboard_event,
    );
    fn wpe_view_backend_dispatch_touch_event(
        _: *mut wpe_view_backend,
        _: *mut wpe_input_touch_event,
    );
    fn webkit_web_view_backend_new(
        backend: *mut wpe_view_backend,
        notify: GDestroyNotify,
        user_data: gpointer,
    ) -> *mut WebKitWebViewBackend;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn rename(__old: *const std::ffi::c_char, __new: *const std::ffi::c_char) -> i32;
    fn fclose(__stream: *mut FILE) -> i32;
    fn fflush(__stream: *mut FILE) -> i32;
    fn fopen(__filename: *const std::ffi::c_char, __modes: *const std::ffi::c_char) -> *mut FILE;
    fn setvbuf(__stream: *mut FILE, __buf: *mut std::ffi::c_char, __modes: i32, __n: size_t)
        -> i32;
    fn fprintf(__stream: *mut FILE, __format: *const std::ffi::c_char, ...) -> i32;
    fn printf(__format: *const std::ffi::c_char, ...) -> i32;
    fn snprintf(
        __s: *mut std::ffi::c_char,
        __maxlen: size_t,
        __format: *const std::ffi::c_char,
        ...
    ) -> i32;
    fn fputc(__c: i32, __stream: *mut FILE) -> i32;
    fn perror(__s: *const std::ffi::c_char);
    fn webkit_web_view_get_type() -> GType;
    fn webkit_web_view_load_uri(web_view: *mut WebKitWebView, uri: *const gchar);
    fn webkit_web_view_load_request(web_view: *mut WebKitWebView, request: *mut WebKitURIRequest);
    fn webkit_web_view_stop_loading(web_view: *mut WebKitWebView);
    fn webkit_web_view_get_title(web_view: *mut WebKitWebView) -> *const gchar;
    fn webkit_web_view_reload(web_view: *mut WebKitWebView);
    fn webkit_web_view_go_back(web_view: *mut WebKitWebView);
    fn webkit_web_view_can_go_back(web_view: *mut WebKitWebView) -> gboolean;
    fn webkit_web_view_go_forward(web_view: *mut WebKitWebView);
    fn webkit_web_view_can_go_forward(web_view: *mut WebKitWebView) -> gboolean;
    fn webkit_web_view_get_back_forward_list(
        web_view: *mut WebKitWebView,
    ) -> *mut WebKitBackForwardList;
    fn webkit_web_view_get_uri(web_view: *mut WebKitWebView) -> *const gchar;
    fn webkit_web_view_evaluate_javascript(
        web_view: *mut WebKitWebView,
        script: *const std::ffi::c_char,
        length: gssize,
        world_name: *const std::ffi::c_char,
        source_uri: *const std::ffi::c_char,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: gpointer,
    );
    fn webkit_web_view_evaluate_javascript_finish(
        web_view: *mut WebKitWebView,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> *mut JSCValue;
    fn wpe_view_backend_exportable_fdo_create(
        _: *const wpe_view_backend_exportable_fdo_client,
        _: *mut ::core::ffi::c_void,
        width: uint32_t,
        height: uint32_t,
    ) -> *mut wpe_view_backend_exportable_fdo;
    fn wpe_view_backend_exportable_fdo_get_view_backend(
        _: *mut wpe_view_backend_exportable_fdo,
    ) -> *mut wpe_view_backend;
    fn wpe_view_backend_exportable_fdo_dispatch_frame_complete(
        _: *mut wpe_view_backend_exportable_fdo,
    );
    fn wpe_view_backend_exportable_fdo_dispatch_release_shm_exported_buffer(
        _: *mut wpe_view_backend_exportable_fdo,
        _: *mut wpe_fdo_shm_exported_buffer,
    );
    fn wpe_fdo_initialize_shm() -> bool;
    fn open(__file: *const std::ffi::c_char, __oflag: i32, ...) -> i32;
    fn lstat(__file: *const std::ffi::c_char, __buf: *mut stat) -> i32;
    fn g_unlink(filename: *const gchar) -> i32;
    fn g_unix_signal_add(signum: gint, handler: GSourceFunc, user_data: gpointer) -> guint;
    fn g_unix_fd_add(
        fd: gint,
        condition: GIOCondition,
        function: GUnixFDSourceFunc,
        user_data: gpointer,
    ) -> guint;
    fn FT_Init_FreeType(alibrary: *mut FT_Library) -> FT_Error;
    fn FT_New_Face(
        library: FT_Library,
        filepathname: *const std::ffi::c_char,
        face_index: FT_Long,
        aface: *mut FT_Face,
    ) -> FT_Error;
    fn dlopen(__file: *const std::ffi::c_char, __mode: i32) -> *mut ::core::ffi::c_void;
    fn dlsym(
        __handle: *mut ::core::ffi::c_void,
        __name: *const std::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn dlerror() -> *mut std::ffi::c_char;
    fn ioctl(__fd: i32, __request: ::core::ffi::c_ulong, ...) -> i32;
    fn mmap(
        __addr: *mut ::core::ffi::c_void,
        __len: size_t,
        __prot: i32,
        __flags: i32,
        __fd: i32,
        __offset: __off_t,
    ) -> *mut ::core::ffi::c_void;
    fn statvfs(__file: *const std::ffi::c_char, __buf: *mut statvfs) -> i32;
    fn kosurf_cache_policy(
        constrained: uint32_t,
        available_disk_bytes: uint64_t,
        seconds_since_trim: uint64_t,
    ) -> uint32_t;
    fn ks_open(_: *const std::ffi::c_char) -> *mut Browser;
    fn ks_close(_: *mut Browser);
    fn ks_place(
        _: *mut Browser,
        _: i32,
        _: *const std::ffi::c_char,
        _: *const std::ffi::c_char,
    ) -> i32;
    fn ks_draw(
        _: *mut Browser,
        _: *mut uint32_t,
        _: i32,
        _: i32,
        _: Option<
            unsafe extern "C" fn(i32, i32, i32, i32, i32, i32, *const std::ffi::c_char) -> (),
        >,
    );
    fn ks_event(_: *mut Browser, _: i32, _: i32, _: i32) -> i32;
    fn ks_destination(_: *mut Browser) -> *const std::ffi::c_char;
    fn ks_reset(_: *mut Browser);
    fn kosurf_panel_present(
        _: *const uint32_t,
        _: *mut uint32_t,
        _: size_t,
        _: int32_t,
        _: int32_t,
        _: int32_t,
        _: PanelDamage,
        _: *mut PanelDamage,
    ) -> int32_t;
    fn kosurf_panel_touch(
        _: *mut PanelTouchState,
        _: *const PanelTouchCalibration,
        _: uint16_t,
        _: uint16_t,
        _: int32_t,
        _: int32_t,
        _: int32_t,
        _: int32_t,
        _: int32_t,
        _: *mut PanelPoint,
    ) -> int32_t;
    fn kosurf_panel_button(_: uint16_t, _: uint16_t, _: int32_t, _: int32_t) -> int32_t;
    fn ks_controls_new() -> *mut Controls;
    fn ks_controls_drop(_: *mut Controls);
    fn ks_invalidate(_: *mut Controls);
    fn ks_toolbar(
        _: *mut Controls,
        _: *mut uint32_t,
        _: i32,
        _: i32,
        _: Paint,
        _: i32,
        _: i32,
        _: *const std::ffi::c_char,
        _: *const std::ffi::c_char,
        _: *const std::ffi::c_char,
    ) -> i32;
    fn ks_tap(_: *mut Controls, _: i32, _: i32, _: i32, _: i32) -> i32;
    fn ks_address(_: *mut Controls) -> *const std::ffi::c_char;
    fn ks_error(_: *mut Controls);
    fn ks_keyboard(_: *mut Controls, _: *mut uint32_t, _: i32, _: i32, _: Paint);
    fn ks_key(_: *mut Controls, _: i32, _: i32, _: i32, _: i32) -> i32;
    fn ks_find(_: *mut Controls, _: i32, _: i32, _: *const std::ffi::c_char) -> i32;
}
pub type size_t = usize;
pub type guint32 = u32;
pub type gint64 = i64;
pub type guint64 = u64;
pub type gssize = i32;
pub type gsize = u32;
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __dev_t = __uint64_t;
pub type __uid_t = u32;
pub type __gid_t = u32;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = u32;
pub type __nlink_t = u32;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = __int64_t;
pub type __pid_t = i32;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_long;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __fsblkcnt_t = ::core::ffi::c_ulong;
pub type __fsfilcnt_t = ::core::ffi::c_ulong;
pub type __syscall_slong_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type gchar = std::ffi::c_char;
pub type glong = ::core::ffi::c_long;
pub type gint = i32;
pub type gboolean = gint;
pub type gulong = ::core::ffi::c_ulong;
pub type guint = u32;
pub type gfloat = ::core::ffi::c_float;
pub type gdouble = ::core::ffi::c_double;
pub type gpointer = *mut ::core::ffi::c_void;
pub type gconstpointer = *const ::core::ffi::c_void;
pub type GDestroyNotify = Option<unsafe extern "C" fn(gpointer) -> ()>;
pub type GBytes = _GBytes;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GPtrArray {
    pub pdata: *mut gpointer,
    pub len: guint,
}
pub type GPtrArray = _GPtrArray;
pub type GQuark = guint32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GError {
    pub domain: GQuark,
    pub code: gint,
    pub message: *mut gchar,
}
pub type GError = _GError;
pub type ssize_t = isize;
pub type int32_t = __int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type GTimeSpan = gint64;
pub type GData = _GData;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dirent {
    pub d_ino: __ino_t,
    pub d_off: __off_t,
    pub d_reclen: ::core::ffi::c_ushort,
    pub d_type: ::core::ffi::c_uchar,
    pub d_name: [std::ffi::c_char; 256],
}
pub type DIR = __dirstream;
pub type GFileSetContentsFlags = u32;
pub const G_FILE_SET_CONTENTS_ONLY_EXISTING: GFileSetContentsFlags = 4;
pub const G_FILE_SET_CONTENTS_DURABLE: GFileSetContentsFlags = 2;
pub const G_FILE_SET_CONTENTS_CONSISTENT: GFileSetContentsFlags = 1;
pub const G_FILE_SET_CONTENTS_NONE: GFileSetContentsFlags = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GList {
    pub data: gpointer,
    pub next: *mut GList,
    pub prev: *mut GList,
}
pub type GList = _GList;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GSList {
    pub data: gpointer,
    pub next: *mut GSList,
}
pub type GSList = _GSList;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type GIOCondition = u32;
pub const G_IO_NVAL: GIOCondition = 32;
pub const G_IO_HUP: GIOCondition = 16;
pub const G_IO_ERR: GIOCondition = 8;
pub const G_IO_PRI: GIOCondition = 2;
pub const G_IO_OUT: GIOCondition = 4;
pub const G_IO_IN: GIOCondition = 1;
pub type GMainContext = _GMainContext;
pub type GMainLoop = _GMainLoop;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GSource {
    pub callback_data: gpointer,
    pub callback_funcs: *mut GSourceCallbackFuncs,
    pub source_funcs: *const GSourceFuncs,
    pub ref_count: guint,
    pub context: *mut GMainContext,
    pub priority: gint,
    pub flags: guint,
    pub source_id: guint,
    pub poll_fds: *mut GSList,
    pub prev: *mut GSource,
    pub next: *mut GSource,
    pub name: *mut std::ffi::c_char,
    pub priv_0: *mut GSourcePrivate,
}
pub type GSourcePrivate = _GSourcePrivate;
pub type GSource = _GSource;
pub type GSourceFuncs = _GSourceFuncs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GSourceFuncs {
    pub prepare: GSourceFuncsPrepareFunc,
    pub check: GSourceFuncsCheckFunc,
    pub dispatch: GSourceFuncsDispatchFunc,
    pub finalize: GSourceFuncsFinalizeFunc,
    pub closure_callback: GSourceFunc,
    pub closure_marshal: GSourceDummyMarshal,
}
pub type GSourceDummyMarshal = Option<unsafe extern "C" fn() -> ()>;
pub type GSourceFunc = Option<unsafe extern "C" fn(gpointer) -> gboolean>;
pub type GSourceFuncsFinalizeFunc = Option<unsafe extern "C" fn(*mut GSource) -> ()>;
pub type GSourceFuncsDispatchFunc =
    Option<unsafe extern "C" fn(*mut GSource, GSourceFunc, gpointer) -> gboolean>;
pub type GSourceFuncsCheckFunc = Option<unsafe extern "C" fn(*mut GSource) -> gboolean>;
pub type GSourceFuncsPrepareFunc =
    Option<unsafe extern "C" fn(*mut GSource, *mut gint) -> gboolean>;
pub type GSourceCallbackFuncs = _GSourceCallbackFuncs;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GSourceCallbackFuncs {
    pub ref_0: Option<unsafe extern "C" fn(gpointer) -> ()>,
    pub unref: Option<unsafe extern "C" fn(gpointer) -> ()>,
    pub get:
        Option<unsafe extern "C" fn(gpointer, *mut GSource, *mut GSourceFunc, *mut gpointer) -> ()>,
}
pub type gunichar = guint32;
pub type GStrv = *mut *mut gchar;
pub type GLogLevelFlags = i32;
pub const G_LOG_LEVEL_MASK: GLogLevelFlags = -4;
pub const G_LOG_LEVEL_DEBUG: GLogLevelFlags = 128;
pub const G_LOG_LEVEL_INFO: GLogLevelFlags = 64;
pub const G_LOG_LEVEL_MESSAGE: GLogLevelFlags = 32;
pub const G_LOG_LEVEL_WARNING: GLogLevelFlags = 16;
pub const G_LOG_LEVEL_CRITICAL: GLogLevelFlags = 8;
pub const G_LOG_LEVEL_ERROR: GLogLevelFlags = 4;
pub const G_LOG_FLAG_FATAL: GLogLevelFlags = 2;
pub const G_LOG_FLAG_RECURSION: GLogLevelFlags = 1;
pub type GRegexCompileFlags = u32;
pub const G_REGEX_JAVASCRIPT_COMPAT: GRegexCompileFlags = 33554432;
pub const G_REGEX_BSR_ANYCRLF: GRegexCompileFlags = 8388608;
pub const G_REGEX_NEWLINE_ANYCRLF: GRegexCompileFlags = 5242880;
pub const G_REGEX_NEWLINE_CRLF: GRegexCompileFlags = 3145728;
pub const G_REGEX_NEWLINE_RESERVED1: GRegexCompileFlags = 4194304;
pub const G_REGEX_NEWLINE_LF: GRegexCompileFlags = 2097152;
pub const G_REGEX_NEWLINE_CR: GRegexCompileFlags = 1048576;
pub const G_REGEX_DUPNAMES: GRegexCompileFlags = 524288;
pub const G_REGEX_FIRSTLINE: GRegexCompileFlags = 262144;
pub const G_REGEX_OPTIMIZE: GRegexCompileFlags = 8192;
pub const G_REGEX_NO_AUTO_CAPTURE: GRegexCompileFlags = 4096;
pub const G_REGEX_RAW: GRegexCompileFlags = 2048;
pub const G_REGEX_UNGREEDY: GRegexCompileFlags = 512;
pub const G_REGEX_DOLLAR_ENDONLY: GRegexCompileFlags = 32;
pub const G_REGEX_ANCHORED: GRegexCompileFlags = 16;
pub const G_REGEX_EXTENDED: GRegexCompileFlags = 8;
pub const G_REGEX_DOTALL: GRegexCompileFlags = 4;
pub const G_REGEX_MULTILINE: GRegexCompileFlags = 2;
pub const G_REGEX_CASELESS: GRegexCompileFlags = 1;
pub const G_REGEX_DEFAULT: GRegexCompileFlags = 0;
pub type GRegexMatchFlags = u32;
pub const G_REGEX_MATCH_NOTEMPTY_ATSTART: GRegexMatchFlags = 268435456;
pub const G_REGEX_MATCH_PARTIAL_HARD: GRegexMatchFlags = 134217728;
pub const G_REGEX_MATCH_PARTIAL_SOFT: GRegexMatchFlags = 32768;
pub const G_REGEX_MATCH_BSR_ANY: GRegexMatchFlags = 16777216;
pub const G_REGEX_MATCH_BSR_ANYCRLF: GRegexMatchFlags = 8388608;
pub const G_REGEX_MATCH_NEWLINE_ANYCRLF: GRegexMatchFlags = 5242880;
pub const G_REGEX_MATCH_NEWLINE_ANY: GRegexMatchFlags = 4194304;
pub const G_REGEX_MATCH_NEWLINE_CRLF: GRegexMatchFlags = 3145728;
pub const G_REGEX_MATCH_NEWLINE_LF: GRegexMatchFlags = 2097152;
pub const G_REGEX_MATCH_NEWLINE_CR: GRegexMatchFlags = 1048576;
pub const G_REGEX_MATCH_PARTIAL: GRegexMatchFlags = 32768;
pub const G_REGEX_MATCH_NOTEMPTY: GRegexMatchFlags = 1024;
pub const G_REGEX_MATCH_NOTEOL: GRegexMatchFlags = 256;
pub const G_REGEX_MATCH_NOTBOL: GRegexMatchFlags = 128;
pub const G_REGEX_MATCH_ANCHORED: GRegexMatchFlags = 16;
pub const G_REGEX_MATCH_DEFAULT: GRegexMatchFlags = 0;
pub type GUri = _GUri;
pub type GUriFlags = u32;
pub const G_URI_FLAGS_SCHEME_NORMALIZE: GUriFlags = 256;
pub const G_URI_FLAGS_ENCODED_FRAGMENT: GUriFlags = 128;
pub const G_URI_FLAGS_ENCODED_PATH: GUriFlags = 64;
pub const G_URI_FLAGS_ENCODED_QUERY: GUriFlags = 32;
pub const G_URI_FLAGS_NON_DNS: GUriFlags = 16;
pub const G_URI_FLAGS_ENCODED: GUriFlags = 8;
pub const G_URI_FLAGS_HAS_AUTH_PARAMS: GUriFlags = 4;
pub const G_URI_FLAGS_HAS_PASSWORD: GUriFlags = 2;
pub const G_URI_FLAGS_PARSE_RELAXED: GUriFlags = 1;
pub const G_URI_FLAGS_NONE: GUriFlags = 0;
pub type GUriHideFlags = u32;
pub const G_URI_HIDE_FRAGMENT: GUriHideFlags = 16;
pub const G_URI_HIDE_QUERY: GUriHideFlags = 8;
pub const G_URI_HIDE_AUTH_PARAMS: GUriHideFlags = 4;
pub const G_URI_HIDE_PASSWORD: GUriHideFlags = 2;
pub const G_URI_HIDE_USERINFO: GUriHideFlags = 1;
pub const G_URI_HIDE_NONE: GUriHideFlags = 0;
pub type GType = gsize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GValue {
    pub g_type: GType,
    pub data: [C2RustUnnamed; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub v_int: gint,
    pub v_uint: guint,
    pub v_long: glong,
    pub v_ulong: gulong,
    pub v_int64: gint64,
    pub v_uint64: guint64,
    pub v_float: gfloat,
    pub v_double: gdouble,
    pub v_pointer: gpointer,
}
pub type GValue = _GValue;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GTypeClass {
    pub g_type: GType,
}
pub type GTypeClass = _GTypeClass;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GTypeInstance {
    pub g_class: *mut GTypeClass,
}
pub type GTypeInstance = _GTypeInstance;
pub type GParamFlags = i32;
pub const G_PARAM_DEPRECATED: GParamFlags = -2147483648;
pub const G_PARAM_EXPLICIT_NOTIFY: GParamFlags = 1073741824;
pub const G_PARAM_STATIC_BLURB: GParamFlags = 128;
pub const G_PARAM_STATIC_NICK: GParamFlags = 64;
pub const G_PARAM_PRIVATE: GParamFlags = 32;
pub const G_PARAM_STATIC_NAME: GParamFlags = 32;
pub const G_PARAM_LAX_VALIDATION: GParamFlags = 16;
pub const G_PARAM_CONSTRUCT_ONLY: GParamFlags = 8;
pub const G_PARAM_CONSTRUCT: GParamFlags = 4;
pub const G_PARAM_READWRITE: GParamFlags = 3;
pub const G_PARAM_WRITABLE: GParamFlags = 2;
pub const G_PARAM_READABLE: GParamFlags = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GParamSpec {
    pub g_type_instance: GTypeInstance,
    pub name: *const gchar,
    pub flags: GParamFlags,
    pub value_type: GType,
    pub owner_type: GType,
    pub _nick: *mut gchar,
    pub _blurb: *mut gchar,
    pub qdata: *mut GData,
    pub ref_count: guint,
    pub param_id: guint,
}
pub type GParamSpec = _GParamSpec;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GClosure {
    pub ref_count_meta_marshal_nouse_n_guards_n_fnotifiers_n_inotifiers_in_inotify_floating_derivative_flag_in_marshal_is_invalid:
        [u8; 4],
    pub marshal: Option<
        unsafe extern "C" fn(
            *mut GClosure,
            *mut GValue,
            guint,
            *const GValue,
            gpointer,
            gpointer,
        ) -> (),
    >,
    pub data: gpointer,
    pub notifiers: *mut GClosureNotifyData,
}
pub type GClosureNotifyData = _GClosureNotifyData;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GClosureNotifyData {
    pub data: gpointer,
    pub notify: GClosureNotify,
}
pub type GClosureNotify = Option<unsafe extern "C" fn(gpointer, *mut GClosure) -> ()>;
pub type GClosure = _GClosure;
pub type GCallback = Option<unsafe extern "C" fn() -> ()>;
pub type GConnectFlags = u32;
pub const G_CONNECT_SWAPPED: GConnectFlags = 2;
pub const G_CONNECT_AFTER: GConnectFlags = 1;
pub const G_CONNECT_DEFAULT: GConnectFlags = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GObject {
    pub g_type_instance: GTypeInstance,
    pub ref_count: guint,
    pub qdata: *mut GData,
}
pub type GObject = _GObject;
pub type GAsyncResult = _GAsyncResult;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GCancellable {
    pub parent_instance: GObject,
    pub priv_0: *mut GCancellablePrivate,
}
pub type GCancellablePrivate = _GCancellablePrivate;
pub type GCancellable = _GCancellable;
pub type GAsyncReadyCallback =
    Option<unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> ()>;
pub type WebKitBackForwardListItem = _WebKitBackForwardListItem;
pub type WebKitBackForwardList = _WebKitBackForwardList;
pub type WebKitCookieManager = _WebKitCookieManager;
pub type WebKitCookiePersistentStorage = u32;
pub const WEBKIT_COOKIE_PERSISTENT_STORAGE_SQLITE: WebKitCookiePersistentStorage = 1;
pub const WEBKIT_COOKIE_PERSISTENT_STORAGE_TEXT: WebKitCookiePersistentStorage = 0;
pub type WebKitCookieAcceptPolicy = u32;
pub const WEBKIT_COOKIE_POLICY_ACCEPT_NO_THIRD_PARTY: WebKitCookieAcceptPolicy = 2;
pub const WEBKIT_COOKIE_POLICY_ACCEPT_NEVER: WebKitCookieAcceptPolicy = 1;
pub const WEBKIT_COOKIE_POLICY_ACCEPT_ALWAYS: WebKitCookieAcceptPolicy = 0;
pub type WebKitURIRequest = _WebKitURIRequest;
pub type WebKitURIResponse = _WebKitURIResponse;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _WebKitWebView {
    pub parent_instance: GObject,
    pub priv_0: *mut WebKitWebViewPrivate,
}
pub type WebKitWebViewPrivate = _WebKitWebViewPrivate;
pub type WebKitWebView = _WebKitWebView;
pub type WebKitFeature = _WebKitFeature;
pub type WebKitFeatureList = _WebKitFeatureList;
pub type WebKitMemoryPressureSettings = _WebKitMemoryPressureSettings;
pub type WebKitNavigationAction = _WebKitNavigationAction;
pub type WebKitWebsiteData = _WebKitWebsiteData;
pub type WebKitWebsiteDataTypes = u32;
pub const WEBKIT_WEBSITE_DATA_ALL: WebKitWebsiteDataTypes = 4095;
pub const WEBKIT_WEBSITE_DATA_DOM_CACHE: WebKitWebsiteDataTypes = 2048;
pub const WEBKIT_WEBSITE_DATA_SERVICE_WORKER_REGISTRATIONS: WebKitWebsiteDataTypes = 1024;
pub const WEBKIT_WEBSITE_DATA_ITP: WebKitWebsiteDataTypes = 512;
pub const WEBKIT_WEBSITE_DATA_HSTS_CACHE: WebKitWebsiteDataTypes = 256;
pub const WEBKIT_WEBSITE_DATA_DEVICE_ID_HASH_SALT: WebKitWebsiteDataTypes = 128;
pub const WEBKIT_WEBSITE_DATA_COOKIES: WebKitWebsiteDataTypes = 64;
pub const WEBKIT_WEBSITE_DATA_INDEXEDDB_DATABASES: WebKitWebsiteDataTypes = 32;
pub const WEBKIT_WEBSITE_DATA_LOCAL_STORAGE: WebKitWebsiteDataTypes = 16;
pub const WEBKIT_WEBSITE_DATA_SESSION_STORAGE: WebKitWebsiteDataTypes = 8;
pub const WEBKIT_WEBSITE_DATA_OFFLINE_APPLICATION_CACHE: WebKitWebsiteDataTypes = 4;
pub const WEBKIT_WEBSITE_DATA_DISK_CACHE: WebKitWebsiteDataTypes = 2;
pub const WEBKIT_WEBSITE_DATA_MEMORY_CACHE: WebKitWebsiteDataTypes = 1;
pub type WebKitWebsiteDataManager = _WebKitWebsiteDataManager;
pub type WebKitNetworkSession = _WebKitNetworkSession;
pub type WebKitSettings = _WebKitSettings;
pub type WebKitUserContentInjectedFrames = u32;
pub const WEBKIT_USER_CONTENT_INJECT_TOP_FRAME: WebKitUserContentInjectedFrames = 1;
pub const WEBKIT_USER_CONTENT_INJECT_ALL_FRAMES: WebKitUserContentInjectedFrames = 0;
pub type WebKitUserScriptInjectionTime = u32;
pub const WEBKIT_USER_SCRIPT_INJECT_AT_DOCUMENT_END: WebKitUserScriptInjectionTime = 1;
pub const WEBKIT_USER_SCRIPT_INJECT_AT_DOCUMENT_START: WebKitUserScriptInjectionTime = 0;
pub type WebKitUserScript = _WebKitUserScript;
pub type WebKitUserContentFilter = _WebKitUserContentFilter;
pub type WebKitUserContentFilterStore = _WebKitUserContentFilterStore;
pub type JSCValue = _JSCValue;
pub type JSCContext = _JSCContext;
pub type WebKitUserContentManager = _WebKitUserContentManager;
pub type WebKitScriptMessageReply = _WebKitScriptMessageReply;
pub type WebKitWebContext = _WebKitWebContext;
pub type WebKitCacheModel = u32;
pub const WEBKIT_CACHE_MODEL_DOCUMENT_BROWSER: WebKitCacheModel = 2;
pub const WEBKIT_CACHE_MODEL_WEB_BROWSER: WebKitCacheModel = 1;
pub const WEBKIT_CACHE_MODEL_DOCUMENT_VIEWER: WebKitCacheModel = 0;
pub type WebKitWebResource = _WebKitWebResource;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wpe_input_keyboard_event {
    pub time: uint32_t,
    pub key_code: uint32_t,
    pub hardware_key_code: uint32_t,
    pub pressed: bool,
    pub modifiers: uint32_t,
}
pub type wpe_input_touch_event_type = u32;
pub const wpe_input_touch_event_type_up: wpe_input_touch_event_type = 3;
pub const wpe_input_touch_event_type_motion: wpe_input_touch_event_type = 2;
pub const wpe_input_touch_event_type_down: wpe_input_touch_event_type = 1;
pub const wpe_input_touch_event_type_null: wpe_input_touch_event_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wpe_input_touch_event_raw {
    pub type_0: wpe_input_touch_event_type,
    pub time: uint32_t,
    pub id: i32,
    pub x: int32_t,
    pub y: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wpe_input_touch_event {
    pub touchpoints: *const wpe_input_touch_event_raw,
    pub touchpoints_length: uint64_t,
    pub type_0: wpe_input_touch_event_type,
    pub id: int32_t,
    pub time: uint32_t,
    pub modifiers: uint32_t,
}
pub type wpe_view_activity_state = u32;
pub const wpe_view_activity_state_in_window: wpe_view_activity_state = 4;
pub const wpe_view_activity_state_focused: wpe_view_activity_state = 2;
pub const wpe_view_activity_state_visible: wpe_view_activity_state = 1;
pub type WebKitWebViewBackend = _WebKitWebViewBackend;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: i32,
    pub _IO_read_ptr: *mut std::ffi::c_char,
    pub _IO_read_end: *mut std::ffi::c_char,
    pub _IO_read_base: *mut std::ffi::c_char,
    pub _IO_write_base: *mut std::ffi::c_char,
    pub _IO_write_ptr: *mut std::ffi::c_char,
    pub _IO_write_end: *mut std::ffi::c_char,
    pub _IO_buf_base: *mut std::ffi::c_char,
    pub _IO_buf_end: *mut std::ffi::c_char,
    pub _IO_save_base: *mut std::ffi::c_char,
    pub _IO_backup_base: *mut std::ffi::c_char,
    pub _IO_save_end: *mut std::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: i32,
    pub _flags2: [u8; 3],
    pub _short_backupbuf: [std::ffi::c_char; 1],
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [std::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub _prevchain: *mut *mut _IO_FILE,
    pub _mode: i32,
    pub _unused2: [std::ffi::c_char; 40],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type WebKitWebProcessTerminationReason = u32;
pub const WEBKIT_WEB_PROCESS_TERMINATED_BY_API: WebKitWebProcessTerminationReason = 2;
pub const WEBKIT_WEB_PROCESS_EXCEEDED_MEMORY_LIMIT: WebKitWebProcessTerminationReason = 1;
pub const WEBKIT_WEB_PROCESS_CRASHED: WebKitWebProcessTerminationReason = 0;
pub type WebKitLoadEvent = u32;
pub const WEBKIT_LOAD_FINISHED: WebKitLoadEvent = 3;
pub const WEBKIT_LOAD_COMMITTED: WebKitLoadEvent = 2;
pub const WEBKIT_LOAD_REDIRECTED: WebKitLoadEvent = 1;
pub const WEBKIT_LOAD_STARTED: WebKitLoadEvent = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wl_resource {
    pub object: wl_object,
    pub destroy: wl_resource_destroy_func_t,
    pub link: wl_list,
    pub destroy_signal: wl_signal,
    pub client: *mut wl_client,
    pub data: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wl_signal {
    pub listener_list: wl_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wl_list {
    pub prev: *mut wl_list,
    pub next: *mut wl_list,
}
pub type wl_resource_destroy_func_t = Option<unsafe extern "C" fn(*mut wl_resource) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wl_object {
    pub interface: *const wl_interface,
    pub implementation: *const ::core::ffi::c_void,
    pub id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wl_interface {
    pub name: *const std::ffi::c_char,
    pub version: i32,
    pub method_count: i32,
    pub methods: *const wl_message,
    pub event_count: i32,
    pub events: *const wl_message,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wl_message {
    pub name: *const std::ffi::c_char,
    pub signature: *const std::ffi::c_char,
    pub types: *mut *const wl_interface,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wpe_view_backend_exportable_fdo_dmabuf_resource {
    pub buffer_resource: *mut wl_resource,
    pub width: uint32_t,
    pub height: uint32_t,
    pub format: uint32_t,
    pub n_planes: uint8_t,
    pub fds: [i32; 4],
    pub strides: [uint32_t; 4],
    pub offsets: [uint32_t; 4],
    pub modifiers: [uint64_t; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wpe_view_backend_exportable_fdo_client {
    pub export_buffer_resource:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut wl_resource) -> ()>,
    pub export_dmabuf_resource: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut wpe_view_backend_exportable_fdo_dmabuf_resource,
        ) -> (),
    >,
    pub export_shm_buffer: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut wpe_fdo_shm_exported_buffer) -> (),
    >,
    pub _wpe_reserved0: Option<unsafe extern "C" fn() -> ()>,
    pub _wpe_reserved1: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub __pad1: ::core::ffi::c_ushort,
    pub st_ino: __ino_t,
    pub st_mode: __mode_t,
    pub st_nlink: __nlink_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub st_rdev: __dev_t,
    pub __pad2: ::core::ffi::c_ushort,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved4: ::core::ffi::c_ulong,
    pub __glibc_reserved5: ::core::ffi::c_ulong,
}
pub type GUnixFDSourceFunc = Option<unsafe extern "C" fn(gint, GIOCondition, gpointer) -> gboolean>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_MemoryRec_ {
    pub user: *mut ::core::ffi::c_void,
    pub alloc: FT_Alloc_Func,
    pub free: FT_Free_Func,
    pub realloc: FT_Realloc_Func,
}
pub type FT_Realloc_Func = Option<
    unsafe extern "C" fn(
        FT_Memory,
        ::core::ffi::c_long,
        ::core::ffi::c_long,
        *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void,
>;
pub type FT_Memory = *mut FT_MemoryRec_;
pub type FT_Free_Func = Option<unsafe extern "C" fn(FT_Memory, *mut ::core::ffi::c_void) -> ()>;
pub type FT_Alloc_Func =
    Option<unsafe extern "C" fn(FT_Memory, ::core::ffi::c_long) -> *mut ::core::ffi::c_void>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_StreamRec_ {
    pub base: *mut ::core::ffi::c_uchar,
    pub size: ::core::ffi::c_ulong,
    pub pos: ::core::ffi::c_ulong,
    pub descriptor: FT_StreamDesc,
    pub pathname: FT_StreamDesc,
    pub read: FT_Stream_IoFunc,
    pub close: FT_Stream_CloseFunc,
    pub memory: FT_Memory,
    pub cursor: *mut ::core::ffi::c_uchar,
    pub limit: *mut ::core::ffi::c_uchar,
}
pub type FT_Stream_CloseFunc = Option<unsafe extern "C" fn(FT_Stream) -> ()>;
pub type FT_Stream = *mut FT_StreamRec_;
pub type FT_Stream_IoFunc = Option<
    unsafe extern "C" fn(
        FT_Stream,
        ::core::ffi::c_ulong,
        *mut ::core::ffi::c_uchar,
        ::core::ffi::c_ulong,
    ) -> ::core::ffi::c_ulong,
>;
pub type FT_StreamDesc = FT_StreamDesc_;
#[derive(Copy, Clone)]
#[repr(C)]
pub union FT_StreamDesc_ {
    pub value: ::core::ffi::c_long,
    pub pointer: *mut ::core::ffi::c_void,
}
pub type FT_Pos = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_Vector_ {
    pub x: FT_Pos,
    pub y: FT_Pos,
}
pub type FT_Vector = FT_Vector_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_BBox_ {
    pub xMin: FT_Pos,
    pub yMin: FT_Pos,
    pub xMax: FT_Pos,
    pub yMax: FT_Pos,
}
pub type FT_BBox = FT_BBox_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_Bitmap_ {
    pub rows: u32,
    pub width: u32,
    pub pitch: i32,
    pub buffer: *mut ::core::ffi::c_uchar,
    pub num_grays: ::core::ffi::c_ushort,
    pub pixel_mode: ::core::ffi::c_uchar,
    pub palette_mode: ::core::ffi::c_uchar,
    pub palette: *mut ::core::ffi::c_void,
}
pub type FT_Bitmap = FT_Bitmap_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_Outline_ {
    pub n_contours: ::core::ffi::c_ushort,
    pub n_points: ::core::ffi::c_ushort,
    pub points: *mut FT_Vector,
    pub tags: *mut ::core::ffi::c_uchar,
    pub contours: *mut ::core::ffi::c_ushort,
    pub flags: i32,
}
pub type FT_Outline = FT_Outline_;
pub type FT_Glyph_Format_ = u32;
pub const FT_GLYPH_FORMAT_SVG: FT_Glyph_Format_ = 1398163232;
pub const FT_GLYPH_FORMAT_PLOTTER: FT_Glyph_Format_ = 1886154612;
pub const FT_GLYPH_FORMAT_OUTLINE: FT_Glyph_Format_ = 1869968492;
pub const FT_GLYPH_FORMAT_BITMAP: FT_Glyph_Format_ = 1651078259;
pub const FT_GLYPH_FORMAT_COMPOSITE: FT_Glyph_Format_ = 1668246896;
pub const FT_GLYPH_FORMAT_NONE: FT_Glyph_Format_ = 0;
pub type FT_Glyph_Format = FT_Glyph_Format_;
pub type FT_String = std::ffi::c_char;
pub type FT_Short = ::core::ffi::c_short;
pub type FT_UShort = ::core::ffi::c_ushort;
pub type FT_Int = i32;
pub type FT_UInt = u32;
pub type FT_Long = ::core::ffi::c_long;
pub type FT_Fixed = ::core::ffi::c_long;
pub type FT_Error = i32;
pub type FT_Generic_Finalizer = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_Generic_ {
    pub data: *mut ::core::ffi::c_void,
    pub finalizer: FT_Generic_Finalizer,
}
pub type FT_Generic = FT_Generic_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_ListNodeRec_ {
    pub prev: FT_ListNode,
    pub next: FT_ListNode,
    pub data: *mut ::core::ffi::c_void,
}
pub type FT_ListNode = *mut FT_ListNodeRec_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_ListRec_ {
    pub head: FT_ListNode,
    pub tail: FT_ListNode,
}
pub type FT_ListRec = FT_ListRec_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_Glyph_Metrics_ {
    pub width: FT_Pos,
    pub height: FT_Pos,
    pub horiBearingX: FT_Pos,
    pub horiBearingY: FT_Pos,
    pub horiAdvance: FT_Pos,
    pub vertBearingX: FT_Pos,
    pub vertBearingY: FT_Pos,
    pub vertAdvance: FT_Pos,
}
pub type FT_Glyph_Metrics = FT_Glyph_Metrics_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_Bitmap_Size_ {
    pub height: FT_Short,
    pub width: FT_Short,
    pub size: FT_Pos,
    pub x_ppem: FT_Pos,
    pub y_ppem: FT_Pos,
}
pub type FT_Bitmap_Size = FT_Bitmap_Size_;
pub type FT_Library = *mut FT_LibraryRec_;
pub type FT_Driver = *mut FT_DriverRec_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_FaceRec_ {
    pub num_faces: FT_Long,
    pub face_index: FT_Long,
    pub face_flags: FT_Long,
    pub style_flags: FT_Long,
    pub num_glyphs: FT_Long,
    pub family_name: *mut FT_String,
    pub style_name: *mut FT_String,
    pub num_fixed_sizes: FT_Int,
    pub available_sizes: *mut FT_Bitmap_Size,
    pub num_charmaps: FT_Int,
    pub charmaps: *mut FT_CharMap,
    pub generic: FT_Generic,
    pub bbox: FT_BBox,
    pub units_per_EM: FT_UShort,
    pub ascender: FT_Short,
    pub descender: FT_Short,
    pub height: FT_Short,
    pub max_advance_width: FT_Short,
    pub max_advance_height: FT_Short,
    pub underline_position: FT_Short,
    pub underline_thickness: FT_Short,
    pub glyph: FT_GlyphSlot,
    pub size: FT_Size,
    pub charmap: FT_CharMap,
    pub driver: FT_Driver,
    pub memory: FT_Memory,
    pub stream: FT_Stream,
    pub sizes_list: FT_ListRec,
    pub autohint: FT_Generic,
    pub extensions: *mut ::core::ffi::c_void,
    pub internal: FT_Face_Internal,
}
pub type FT_Face_Internal = *mut FT_Face_InternalRec_;
pub type FT_CharMap = *mut FT_CharMapRec_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_CharMapRec_ {
    pub face: FT_Face,
    pub encoding: FT_Encoding,
    pub platform_id: FT_UShort,
    pub encoding_id: FT_UShort,
}
pub type FT_Encoding = FT_Encoding_;
pub type FT_Encoding_ = u32;
pub const FT_ENCODING_APPLE_ROMAN: FT_Encoding_ = 1634889070;
pub const FT_ENCODING_OLD_LATIN_2: FT_Encoding_ = 1818326066;
pub const FT_ENCODING_ADOBE_LATIN_1: FT_Encoding_ = 1818326065;
pub const FT_ENCODING_ADOBE_CUSTOM: FT_Encoding_ = 1094992451;
pub const FT_ENCODING_ADOBE_EXPERT: FT_Encoding_ = 1094992453;
pub const FT_ENCODING_ADOBE_STANDARD: FT_Encoding_ = 1094995778;
pub const FT_ENCODING_MS_JOHAB: FT_Encoding_ = 1785686113;
pub const FT_ENCODING_MS_WANSUNG: FT_Encoding_ = 2002873971;
pub const FT_ENCODING_MS_BIG5: FT_Encoding_ = 1651074869;
pub const FT_ENCODING_MS_GB2312: FT_Encoding_ = 1734484000;
pub const FT_ENCODING_MS_SJIS: FT_Encoding_ = 1936353651;
pub const FT_ENCODING_GB2312: FT_Encoding_ = 1734484000;
pub const FT_ENCODING_JOHAB: FT_Encoding_ = 1785686113;
pub const FT_ENCODING_WANSUNG: FT_Encoding_ = 2002873971;
pub const FT_ENCODING_BIG5: FT_Encoding_ = 1651074869;
pub const FT_ENCODING_PRC: FT_Encoding_ = 1734484000;
pub const FT_ENCODING_SJIS: FT_Encoding_ = 1936353651;
pub const FT_ENCODING_UNICODE: FT_Encoding_ = 1970170211;
pub const FT_ENCODING_MS_SYMBOL: FT_Encoding_ = 1937337698;
pub const FT_ENCODING_NONE: FT_Encoding_ = 0;
pub type FT_Face = *mut FT_FaceRec_;
pub type FT_Size = *mut FT_SizeRec_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_SizeRec_ {
    pub face: FT_Face,
    pub generic: FT_Generic,
    pub metrics: FT_Size_Metrics,
    pub internal: FT_Size_Internal,
}
pub type FT_Size_Internal = *mut FT_Size_InternalRec_;
pub type FT_Size_Metrics = FT_Size_Metrics_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_Size_Metrics_ {
    pub x_ppem: FT_UShort,
    pub y_ppem: FT_UShort,
    pub x_scale: FT_Fixed,
    pub y_scale: FT_Fixed,
    pub ascender: FT_Pos,
    pub descender: FT_Pos,
    pub height: FT_Pos,
    pub max_advance: FT_Pos,
}
pub type FT_GlyphSlot = *mut FT_GlyphSlotRec_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct FT_GlyphSlotRec_ {
    pub library: FT_Library,
    pub face: FT_Face,
    pub next: FT_GlyphSlot,
    pub glyph_index: FT_UInt,
    pub generic: FT_Generic,
    pub metrics: FT_Glyph_Metrics,
    pub linearHoriAdvance: FT_Fixed,
    pub linearVertAdvance: FT_Fixed,
    pub advance: FT_Vector,
    pub format: FT_Glyph_Format,
    pub bitmap: FT_Bitmap,
    pub bitmap_left: FT_Int,
    pub bitmap_top: FT_Int,
    pub outline: FT_Outline,
    pub num_subglyphs: FT_UInt,
    pub subglyphs: FT_SubGlyph,
    pub control_data: *mut ::core::ffi::c_void,
    pub control_len: ::core::ffi::c_long,
    pub lsb_delta: FT_Pos,
    pub rsb_delta: FT_Pos,
    pub other: *mut ::core::ffi::c_void,
    pub internal: FT_Slot_Internal,
}
pub type FT_Slot_Internal = *mut FT_Slot_InternalRec_;
pub type FT_SubGlyph = *mut FT_SubGlyphRec_;
pub type __u16 = ::core::ffi::c_ushort;
pub type __s32 = i32;
pub type __u32 = u32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fb_fix_screeninfo {
    pub id: [std::ffi::c_char; 16],
    pub smem_start: ::core::ffi::c_ulong,
    pub smem_len: __u32,
    pub type_0: __u32,
    pub type_aux: __u32,
    pub visual: __u32,
    pub xpanstep: __u16,
    pub ypanstep: __u16,
    pub ywrapstep: __u16,
    pub line_length: __u32,
    pub mmio_start: ::core::ffi::c_ulong,
    pub mmio_len: __u32,
    pub accel: __u32,
    pub capabilities: __u16,
    pub reserved: [__u16; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fb_bitfield {
    pub offset: __u32,
    pub length: __u32,
    pub msb_right: __u32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fb_var_screeninfo {
    pub xres: __u32,
    pub yres: __u32,
    pub xres_virtual: __u32,
    pub yres_virtual: __u32,
    pub xoffset: __u32,
    pub yoffset: __u32,
    pub bits_per_pixel: __u32,
    pub grayscale: __u32,
    pub red: fb_bitfield,
    pub green: fb_bitfield,
    pub blue: fb_bitfield,
    pub transp: fb_bitfield,
    pub nonstd: __u32,
    pub activate: __u32,
    pub height: __u32,
    pub width: __u32,
    pub accel_flags: __u32,
    pub pixclock: __u32,
    pub left_margin: __u32,
    pub right_margin: __u32,
    pub upper_margin: __u32,
    pub lower_margin: __u32,
    pub hsync_len: __u32,
    pub vsync_len: __u32,
    pub sync: __u32,
    pub vmode: __u32,
    pub rotate: __u32,
    pub colorspace: __u32,
    pub reserved: [__u32; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct input_event {
    pub time: timeval,
    pub type_0: __u16,
    pub code: __u16,
    pub value: __s32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct input_absinfo {
    pub value: __s32,
    pub minimum: __s32,
    pub maximum: __s32,
    pub fuzz: __s32,
    pub flat: __s32,
    pub resolution: __s32,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct statvfs {
    pub f_bsize: ::core::ffi::c_ulong,
    pub f_frsize: ::core::ffi::c_ulong,
    pub f_blocks: __fsblkcnt_t,
    pub f_bfree: __fsblkcnt_t,
    pub f_bavail: __fsblkcnt_t,
    pub f_files: __fsfilcnt_t,
    pub f_ffree: __fsfilcnt_t,
    pub f_favail: __fsfilcnt_t,
    pub f_fsid: ::core::ffi::c_ulong,
    pub __f_unused: i32,
    pub f_flag: ::core::ffi::c_ulong,
    pub f_namemax: ::core::ffi::c_ulong,
    pub f_type: u32,
    pub __f_spare: [i32; 5],
}
pub type C2RustUnnamed_0 = u32;
pub const CACHE_TRIM_DISK: C2RustUnnamed_0 = 2;
pub const CACHE_LOW_MEMORY: C2RustUnnamed_0 = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BrowserCache {
    pub context: *mut WebKitWebContext,
    pub manager: *mut WebKitWebsiteDataManager,
    pub cache_dir: *mut std::ffi::c_char,
    pub source: guint,
    pub last_trim: gint64,
    pub constrained: gboolean,
    pub clearing: gboolean,
}
pub type Paint =
    Option<unsafe extern "C" fn(i32, i32, i32, i32, i32, i32, i32, *const std::ffi::c_char) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_1 {
    pub open: Option<unsafe extern "C" fn(i32) -> i32>,
    pub damage: Option<unsafe extern "C" fn(i32, i32, i32, i32, i64) -> ()>,
    pub interaction: Option<unsafe extern "C" fn(i32, i64) -> ()>,
    pub tick: Option<unsafe extern "C" fn(i64) -> ()>,
    pub next_ms: Option<unsafe extern "C" fn(i64) -> i32>,
    pub clean: Option<unsafe extern "C" fn(i32) -> ()>,
    pub close: Option<unsafe extern "C" fn() -> ()>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PanelDamage {
    pub x: int32_t,
    pub y: int32_t,
    pub w: int32_t,
    pub h: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ArtifactFilterLoad {
    pub loop_0: *mut GMainLoop,
    pub filter: *mut WebKitUserContentFilter,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PanelTouchState {
    pub slot: int32_t,
    pub down: int32_t,
    pub was_down: int32_t,
    pub raw_x: int32_t,
    pub raw_y: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PanelTouchCalibration {
    pub min_x: int32_t,
    pub min_y: int32_t,
    pub width: int32_t,
    pub height: int32_t,
    pub swap_xy: int32_t,
    pub mirror_x: int32_t,
    pub mirror_y: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct PanelPoint {
    pub x: int32_t,
    pub y: int32_t,
}
pub type C2RustUnnamed_2 = u32;
pub const PANEL_TOUCH_UP: C2RustUnnamed_2 = 3;
pub const PANEL_TOUCH_MOVE: C2RustUnnamed_2 = 2;
pub const PANEL_TOUCH_DOWN: C2RustUnnamed_2 = 1;
pub type C2RustUnnamed_3 = i32;
pub const PANEL_SENSOR: C2RustUnnamed_3 = 4;
pub const PANEL_KEY_PRESS: C2RustUnnamed_3 = 2;
pub const PANEL_PAGE_DOWN: C2RustUnnamed_3 = 1;
pub const PANEL_PAGE_UP: C2RustUnnamed_3 = -1;
pub type C2RustUnnamed_4 = u32;
pub const T_HOME: C2RustUnnamed_4 = 4;
pub const T_VIEW: C2RustUnnamed_4 = 3;
pub const T_KEY: C2RustUnnamed_4 = 2;
pub const T_UI: C2RustUnnamed_4 = 1;
pub const T_NONE: C2RustUnnamed_4 = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_5 {
    pub in_0: *const std::ffi::c_char,
    pub out: *const std::ffi::c_char,
}
pub const SIGUSR2: i32 = 12i32;
pub const SIGWINCH: i32 = 28i32;
pub const SIGINT: i32 = 2i32;
pub const SIGTERM: i32 = 15i32;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: i32 = 1i32;
pub const false_0: i32 = 0i32;
pub const __S_IFMT: i32 = 0o170000 as i32;
pub const O_RDONLY: i32 = 0i32;
pub const O_RDWR: i32 = 0o2 as i32;
pub const O_NONBLOCK: i32 = 0o4000 as i32;
pub const __O_CLOEXEC: i32 = 0o2000000 as i32;
pub const O_CLOEXEC: i32 = __O_CLOEXEC;
pub const UINT64_MAX: u64 = 18446744073709551615 as u64;
pub const G_SOURCE_REMOVE: i32 = FALSE;
pub const G_SOURCE_CONTINUE: i32 = TRUE;
#[inline(always)]
unsafe extern "C" fn g_strdup_inline(mut str: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    if 0 != 0 && str.is_null() {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    if 0 != 0 && !str.is_null() && 0 != 0 {
        let len: size_t = (strlen(str) as size_t).wrapping_add(1 as size_t);
        let mut dup_str: *mut std::ffi::c_char = g_malloc(len as gsize) as *mut std::ffi::c_char;
        return memcpy(
            dup_str as *mut ::core::ffi::c_void,
            str as *const ::core::ffi::c_void,
            len,
        ) as *mut std::ffi::c_char;
    }
    return g_strdup(str as *const gchar) as *mut std::ffi::c_char;
}
pub const G_LOG_DOMAIN: *mut gchar = ::core::ptr::null_mut::<gchar>();
pub const G_USEC_PER_SEC: i32 = 1000000i32;
pub const RTLD_NOW: i32 = 0x2 as i32;
pub const _IOC_NRBITS: i32 = 8i32;
pub const _IOC_TYPEBITS: i32 = 8i32;
pub const _IOC_SIZEBITS: i32 = 14i32;
pub const _IOC_NRSHIFT: i32 = 0i32;
pub const _IOC_TYPESHIFT: i32 = _IOC_NRSHIFT + _IOC_NRBITS;
pub const _IOC_SIZESHIFT: i32 = _IOC_TYPESHIFT + _IOC_TYPEBITS;
pub const _IOC_DIRSHIFT: i32 = _IOC_SIZESHIFT + _IOC_SIZEBITS;
pub const KEY_PAGEDOWN: i32 = 109i32;
pub const KEY_F23: i32 = 193i32;
pub const KEY_F24: i32 = 194i32;
pub const ABS_MT_POSITION_X: i32 = 0x35 as i32;
pub const _IOLBF: i32 = 1i32;
pub const PROT_READ: i32 = 0x1 as i32;
pub const PROT_WRITE: i32 = 0x2 as i32;
pub const MAP_SHARED: i32 = 0x1 as i32;
pub const FBIOGET_VSCREENINFO: i32 = 0x4600 as i32;
pub const FBIOGET_FSCREENINFO: i32 = 0x4602 as i32;
pub const EVIOCGRAB: usize = (1 as usize) << _IOC_DIRSHIFT
    | (('E' as i32) << _IOC_TYPESHIFT) as usize
    | ((0x90 as i32) << _IOC_NRSHIFT) as usize
    | (::core::mem::size_of::<i32>() as usize) << _IOC_SIZESHIFT;
pub const MAP_FAILED: *mut ::core::ffi::c_void = -(1i32) as *mut ::core::ffi::c_void;
unsafe extern "C" fn browser_cache_free(mut data: gpointer) {
    let mut cache: *mut BrowserCache = data as *mut BrowserCache;
    if (*cache).source != 0 {
        g_source_remove((*cache).source);
    }
    g_object_unref((*cache).manager as gpointer);
    if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
        g_free_sized(
            (*cache).cache_dir as gpointer,
            (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
        );
    } else {
        g_free((*cache).cache_dir as gpointer);
    };
    if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
        g_free_sized(
            cache as gpointer,
            (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
        );
    } else {
        g_free(cache as gpointer);
    };
}
unsafe extern "C" fn browser_cache_cleared(
    mut manager: *mut GObject,
    mut result: *mut GAsyncResult,
    mut data: gpointer,
) {
    let mut cache: *mut BrowserCache = data as *mut BrowserCache;
    let mut error: *mut GError = ::core::ptr::null_mut::<GError>();
    if webkit_website_data_manager_clear_finish(
        manager as *mut ::core::ffi::c_void as *mut WebKitWebsiteDataManager,
        result,
        &raw mut error,
    ) == 0
    {
        g_log(
            G_LOG_DOMAIN,
            G_LOG_LEVEL_WARNING,
            b"WebKit disk cache clear failed: %s\0" as *const u8 as *const gchar,
            if !error.is_null() {
                (*error).message as *const gchar
            } else {
                b"unknown error\0" as *const u8 as *const gchar
            },
        );
    }
    if !error.is_null() {
        g_error_free(error);
    }
    (*cache).clearing = FALSE as gboolean;
    g_object_unref((*cache).context as gpointer);
}
unsafe extern "C" fn browser_cache_check(mut data: gpointer) -> gboolean {
    let mut cache: *mut BrowserCache = data as *mut BrowserCache;
    let mut stats: statvfs = statvfs {
        f_bsize: 0,
        f_frsize: 0,
        f_blocks: 0,
        f_bfree: 0,
        f_bavail: 0,
        f_files: 0,
        f_ffree: 0,
        f_favail: 0,
        f_fsid: 0,
        __f_unused: 0,
        f_flag: 0,
        f_namemax: 0,
        f_type: 0,
        __f_spare: [0; 5],
    };
    let mut available: uint64_t = UINT64_MAX as uint64_t;
    if statvfs((*cache).cache_dir, &raw mut stats) == 0i32
        && stats.f_frsize > 0 as ::core::ffi::c_ulong
        && stats.f_bavail as u64 <= UINT64_MAX.wrapping_div(stats.f_frsize as u64)
    {
        available = (stats.f_bavail as uint64_t).wrapping_mul(stats.f_frsize as uint64_t);
    }
    let mut now: gint64 = g_get_monotonic_time();
    let mut elapsed: uint64_t = if (*cache).last_trim != 0 {
        ((now - (*cache).last_trim) as uint64_t).wrapping_div(G_USEC_PER_SEC as uint64_t)
    } else {
        UINT64_MAX as uint64_t
    };
    let mut policy: uint32_t =
        kosurf_cache_policy((*cache).constrained as uint32_t, available, elapsed);
    let mut constrained: gboolean =
        (policy & CACHE_LOW_MEMORY as i32 as uint32_t != 0 as uint32_t) as i32;
    if constrained != (*cache).constrained {
        webkit_web_context_set_cache_model(
            (*cache).context,
            (if constrained != 0 {
                WEBKIT_CACHE_MODEL_DOCUMENT_VIEWER as i32
            } else {
                WEBKIT_CACHE_MODEL_DOCUMENT_BROWSER as i32
            }) as WebKitCacheModel,
        );
        (*cache).constrained = constrained;
    }
    if policy & CACHE_TRIM_DISK as i32 as uint32_t != 0 && (*cache).clearing == 0 {
        (*cache).clearing = TRUE as gboolean;
        (*cache).last_trim = now;
        g_object_ref((*cache).context as gpointer);
        webkit_website_data_manager_clear(
            (*cache).manager,
            WEBKIT_WEBSITE_DATA_DISK_CACHE,
            0 as GTimeSpan,
            ::core::ptr::null_mut::<GCancellable>(),
            Some(
                browser_cache_cleared
                    as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> (),
            ),
            cache as gpointer,
        );
    }
    return G_SOURCE_CONTINUE;
}
unsafe extern "C" fn browser_cache_start(
    mut context: *mut WebKitWebContext,
    mut session_0: *mut WebKitNetworkSession,
    mut home_0: *const std::ffi::c_char,
) {
    let mut cache: *mut BrowserCache =
        g_malloc0((::core::mem::size_of::<BrowserCache>() as gsize).wrapping_mul(1 as gsize))
            as *mut BrowserCache;
    (*cache).context = context;
    (*cache).manager =
        g_object_ref(webkit_network_session_get_website_data_manager(session_0) as gpointer)
            as *mut WebKitWebsiteDataManager;
    (*cache).cache_dir = g_build_filename(
        home_0 as *const gchar,
        b"cache\0" as *const u8 as *const std::ffi::c_char,
        NULL_0,
    ) as *mut std::ffi::c_char;
    g_object_set_data_full(
        context as *mut ::core::ffi::c_void as *mut GObject,
        b"kosurf-cache\0" as *const u8 as *const gchar,
        cache as gpointer,
        Some(browser_cache_free as unsafe extern "C" fn(gpointer) -> ()),
    );
    (*cache).source = g_timeout_add_seconds(
        30 as guint,
        Some(browser_cache_check as unsafe extern "C" fn(gpointer) -> gboolean),
        cache as gpointer,
    );
    browser_cache_check(cache as gpointer);
    g_print(
        b"cache: adaptive (%s)\n\0" as *const u8 as *const gchar,
        if (*cache).constrained != 0 {
            b"low memory\0" as *const u8 as *const std::ffi::c_char
        } else {
            b"normal\0" as *const u8 as *const std::ffi::c_char
        },
    );
}
static mut browser: *mut Browser = ::core::ptr::null::<Browser>() as *mut Browser;
static mut native_home: i32 = 0;
static mut committed: i32 = 0;
static mut visit_timer: guint = 0;
pub const PW: i32 = 1264i32;
pub const PH: i32 = 1680i32;
pub const SCALE: i32 = 2i32;
pub const BAR: i32 = 112i32;
pub const KEY_ROW_H: i32 = 112i32;
pub const KB_H: i32 = KEY_ROW_H * 5i32 + 30i32;
pub const SWITCH_FILE: [std::ffi::c_char; 29] = unsafe {
    ::core::mem::transmute::<[u8; 29], [std::ffi::c_char; 29]>(*b"/tmp/run/artifact-navigation\0")
};
pub const SWITCH_STATUS: i32 = 42i32;
pub const NAVIGATION_LIMIT: i32 = 4096i32;
static mut start_page: *const std::ffi::c_char =
    b"file:///opt/kosurf/start.html\0" as *const u8 as *const std::ffi::c_char;
static mut artifact_requested: gboolean = 0;
static mut artifact_mode: gboolean = 0;
static mut artifact_committed: gboolean = 0;
unsafe extern "C" fn artifact_parse_https(mut uri: *const std::ffi::c_char) -> *mut GUri {
    if uri.is_null() {
        return ::core::ptr::null_mut::<GUri>();
    }
    let mut parsed: *mut GUri = g_uri_parse(
        uri as *const gchar,
        G_URI_FLAGS_ENCODED,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    if parsed.is_null() {
        return ::core::ptr::null_mut::<GUri>();
    }
    let mut port: i32 = g_uri_get_port(parsed) as i32;
    if g_ascii_strcasecmp(
        g_uri_get_scheme(parsed),
        b"https\0" as *const u8 as *const gchar,
    ) != 0
        || !g_uri_get_userinfo(parsed).is_null()
        || g_uri_get_host(parsed).is_null()
        || port != -(1i32) && port != 443i32
    {
        g_uri_unref(parsed);
        return ::core::ptr::null_mut::<GUri>();
    }
    return parsed;
}
unsafe extern "C" fn is_artifact_url(mut uri: *const std::ffi::c_char) -> gboolean {
    let mut parsed: *mut GUri = artifact_parse_https(uri);
    let _drop_parsed = Release(parsed.cast(), unref_uri);
    return (!parsed.is_null()
        && g_ascii_strcasecmp(
            g_uri_get_host(parsed),
            b"claude.ai\0" as *const u8 as *const gchar,
        ) == 0
        && (if 0 != 0 {
            ({
                let _str: *const std::ffi::c_char =
                    g_uri_get_path(parsed) as *const std::ffi::c_char;
                let _prefix: *const std::ffi::c_char =
                    b"/artifact/\0" as *const u8 as *const std::ffi::c_char;
                let mut _result: gboolean = FALSE;
                if _str.is_null() || _prefix.is_null() {
                    _result = g_str_has_prefix(_str as *const gchar, _prefix as *const gchar);
                } else {
                    let _str_len: size_t =
                        strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                    let _prefix_len: size_t =
                        strlen(_prefix.offset(_prefix.is_null() as i32 as isize)) as size_t;
                    if _str_len >= _prefix_len {
                        _result = (memcmp(
                            _str.offset(_str.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _prefix.offset(_prefix.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _prefix_len,
                        ) == 0i32) as i32 as gboolean;
                    }
                }
                _result
            })
        } else {
            g_str_has_prefix(
                g_uri_get_path(parsed),
                b"/artifact/\0" as *const u8 as *const gchar,
            )
        }) != 0
        && *g_uri_get_path(parsed).offset(
            (::core::mem::size_of::<[std::ffi::c_char; 11]>() as usize).wrapping_sub(1 as usize)
                as isize,
        ) as i32
            != 0) as i32;
}
static mut rotation: i32 = 0;
static mut LH: i32 = PH;
static mut LW: i32 = PW;
static mut canvas: *mut uint32_t = ::core::ptr::null::<uint32_t>() as *mut uint32_t;
static mut fb: *mut uint8_t = ::core::ptr::null::<uint8_t>() as *mut uint8_t;
static mut fb_stride: i32 = PW * 4i32;
static mut fb_fd: i32 = -(1i32);
static mut selftest: i32 = 0;
static mut ek: C2RustUnnamed_1 = C2RustUnnamed_1 {
    open: None,
    damage: None,
    interaction: None,
    tick: None,
    next_ms: None,
    clean: None,
    close: None,
};
unsafe extern "C" fn now_ms() -> i64 {
    return g_get_monotonic_time() as i64 / 1000 as i64;
}
#[inline]
unsafe extern "C" fn px_at(mut x: i32, mut y: i32) -> *mut uint32_t {
    return canvas
        .offset((y as size_t).wrapping_mul(LW as size_t) as isize)
        .offset(x as isize);
}
unsafe extern "C" fn present(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    let mut rect: PanelDamage = PanelDamage {
        x: x as int32_t,
        y: y as int32_t,
        w: w as int32_t,
        h: h as int32_t,
    };
    let mut damage: PanelDamage = PanelDamage {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    };
    if kosurf_panel_present(
        canvas,
        fb as *mut uint32_t,
        (fb_stride as size_t).wrapping_div(4 as size_t),
        PW as int32_t,
        PH as int32_t,
        rotation as int32_t,
        rect,
        &raw mut damage,
    ) != 0
        && ek.damage.is_some()
    {
        ek.damage.expect("non-null function pointer")(
            damage.x as i32,
            damage.y as i32,
            damage.w as i32,
            damage.h as i32,
            now_ms(),
        );
        schedule_refresh();
    }
}
#[inline]
unsafe extern "C" fn put(mut x: i32, mut y: i32, mut g: i32) {
    if x < 0i32 || y < 0i32 || x >= LW || y >= LH {
        return;
    }
    *px_at(x, y) =
        0xff000000 as uint32_t | (g as uint32_t) << 16i32 | (g as uint32_t) << 8i32 | g as uint32_t;
}
unsafe extern "C" fn fill(mut x: i32, mut y: i32, mut w: i32, mut h: i32, mut g: i32) {
    let mut j: i32 = y;
    while j < y + h {
        let mut i: i32 = x;
        while i < x + w {
            put(i, j, g);
            i += 1;
        }
        j += 1;
    }
}
static mut ft: FT_Library = ::core::ptr::null::<FT_LibraryRec_>() as *mut FT_LibraryRec_;
static mut bold: FT_Face = ::core::ptr::null::<FT_FaceRec_>() as *mut FT_FaceRec_;
static mut face: FT_Face = ::core::ptr::null::<FT_FaceRec_>() as *mut FT_FaceRec_;
unsafe extern "C" fn text_centered(
    mut f: FT_Face,
    mut px: i32,
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut s: *const std::ffi::c_char,
    mut fg: i32,
    mut bg: i32,
) {
    text(
        f,
        px,
        x + (w - text_width(f, px, s)) / 2i32,
        y + h / 2i32,
        s,
        fg,
        bg,
        x + w,
    );
}
static mut exportable: *mut wpe_view_backend_exportable_fdo =
    ::core::ptr::null::<wpe_view_backend_exportable_fdo>() as *mut wpe_view_backend_exportable_fdo;
static mut vb: *mut wpe_view_backend =
    ::core::ptr::null::<wpe_view_backend>() as *mut wpe_view_backend;
static mut view: *mut WebKitWebView = ::core::ptr::null::<WebKitWebView>() as *mut WebKitWebView;
static mut loop_0: *mut GMainLoop = ::core::ptr::null::<GMainLoop>() as *mut GMainLoop;
static mut home: *const std::ffi::c_char =
    b"/home/kosurf\0" as *const u8 as *const std::ffi::c_char;
static mut quit_reason: *const std::ffi::c_char = b"exit\0" as *const u8 as *const std::ffi::c_char;
static mut frames: i32 = 0;
static mut page_stopped: i32 = 0;
static mut kb_visible: i32 = 0;
static mut view_h: i32 = 0;
static mut loading: i32 = 0;
static mut asleep: i32 = 0;
static mut switching: gboolean = 0;
static mut artifact_return: *mut std::ffi::c_char =
    ::core::ptr::null::<std::ffi::c_char>() as *mut std::ffi::c_char;
static mut retry_uri: *mut std::ffi::c_char =
    ::core::ptr::null::<std::ffi::c_char>() as *mut std::ffi::c_char;
static mut retry_timer: guint = 0;
static mut retry_checks: u32 = 0;
unsafe extern "C" fn navigation_path(mut uri: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    if uri.is_null()
        || strlen(uri) > NAVIGATION_LIMIT as size_t
        || !strpbrk(uri, b"\r\n\0" as *const u8 as *const std::ffi::c_char).is_null()
    {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    if strcmp(uri, start_page) == 0 {
        return g_strdup_inline(start_page);
    }
    let mut parsed: *mut GUri = g_uri_parse(
        uri as *const gchar,
        G_URI_FLAGS_ENCODED,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    let _drop_parsed = Release(parsed.cast(), unref_uri);
    if parsed.is_null()
        || !g_uri_get_userinfo(parsed).is_null()
        || g_uri_get_host(parsed).is_null()
        || !(strcmp(
            g_uri_get_scheme(parsed) as *const std::ffi::c_char,
            b"https\0" as *const u8 as *const std::ffi::c_char,
        ) == 0i32)
            && !(strcmp(
                g_uri_get_scheme(parsed) as *const std::ffi::c_char,
                b"http\0" as *const u8 as *const std::ffi::c_char,
            ) == 0i32)
    {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    return g_uri_to_string_partial(
        parsed,
        (G_URI_HIDE_QUERY as i32 | G_URI_HIDE_FRAGMENT as i32) as GUriHideFlags,
    );
}
unsafe extern "C" fn is_claude_library(mut uri: *const std::ffi::c_char) -> gboolean {
    let mut parsed: *mut GUri = artifact_parse_https(uri);
    let _drop_parsed = Release(parsed.cast(), unref_uri);
    if parsed.is_null()
        || g_ascii_strcasecmp(
            g_uri_get_host(parsed),
            b"claude.ai\0" as *const u8 as *const gchar,
        ) != 0
    {
        return FALSE;
    }
    let mut path: *const std::ffi::c_char = g_uri_get_path(parsed) as *const std::ffi::c_char;
    return (strcmp(
        path,
        b"/artifacts\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
        || strcmp(
            path,
            b"/artifacts/\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
        || (if 0 != 0 {
            ({
                let _str: *const std::ffi::c_char = path;
                let _prefix: *const std::ffi::c_char =
                    b"/chat/\0" as *const u8 as *const std::ffi::c_char;
                let mut _result: gboolean = FALSE;
                if _str.is_null() || _prefix.is_null() {
                    _result = g_str_has_prefix(_str as *const gchar, _prefix as *const gchar);
                } else {
                    let _str_len: size_t =
                        strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                    let _prefix_len: size_t =
                        strlen(_prefix.offset(_prefix.is_null() as i32 as isize)) as size_t;
                    if _str_len >= _prefix_len {
                        _result = (memcmp(
                            _str.offset(_str.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _prefix.offset(_prefix.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _prefix_len,
                        ) == 0i32) as i32 as gboolean;
                    }
                }
                _result
            })
        } else {
            g_str_has_prefix(
                path as *const gchar,
                b"/chat/\0" as *const u8 as *const gchar,
            )
        }) != 0
            && g_uuid_string_is_valid(
                path.offset(strlen(b"/chat/\0" as *const u8 as *const std::ffi::c_char) as isize),
            ) != 0) as i32;
}
unsafe extern "C" fn remember_library(mut uri: *const std::ffi::c_char) {
    if is_claude_library(uri) != 0 || !uri.is_null() && strcmp(uri, start_page) == 0 {
        if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
            g_free_sized(
                artifact_return as gpointer,
                (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
            );
        } else {
            g_free(artifact_return as gpointer);
        };
        artifact_return = navigation_path(uri);
    }
}
unsafe extern "C" fn finish_switch(mut data: gpointer) -> gboolean {
    if !view.is_null() {
        webkit_web_view_stop_loading(view);
    }
    g_main_loop_quit(loop_0);
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn switch_browser(mut uri: *const std::ffi::c_char) -> gboolean {
    if selftest != 0 {
        return FALSE;
    }
    if switching != 0 {
        return TRUE;
    }
    if is_artifact_url(uri) == artifact_requested {
        return FALSE;
    }
    let mut target_0: *mut std::ffi::c_char = navigation_path(uri);
    let _drop_target_0 = Release(target_0.cast(), g_free);
    if target_0.is_null() {
        return FALSE;
    }
    let mut record: *mut std::ffi::c_char = g_strdup_printf(
        b"%s\n%s\n\0" as *const u8 as *const gchar,
        target_0,
        if !artifact_return.is_null() {
            artifact_return as *const std::ffi::c_char
        } else {
            start_page
        },
    ) as *mut std::ffi::c_char;
    let _drop_record = Release(record.cast(), g_free);
    if g_file_set_contents_full(
        SWITCH_FILE.as_ptr() as *const gchar,
        record,
        -(1 as gssize),
        G_FILE_SET_CONTENTS_CONSISTENT,
        0o600 as i32,
        ::core::ptr::null_mut::<*mut GError>(),
    ) == 0
    {
        fprintf(
            stderr,
            b"could not save browser navigation\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return FALSE;
    }
    switching = TRUE as gboolean;
    g_idle_add(
        Some(finish_switch as unsafe extern "C" fn(gpointer) -> gboolean),
        NULL_0,
    );
    return TRUE;
}
unsafe extern "C" fn read_switch() -> *mut std::ffi::c_char {
    let mut st: stat = stat {
        st_dev: 0,
        __pad1: 0,
        st_ino: 0,
        st_mode: 0,
        st_nlink: 0,
        st_uid: 0,
        st_gid: 0,
        st_rdev: 0,
        __pad2: 0,
        st_size: 0,
        st_blksize: 0,
        st_blocks: 0,
        st_atim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_mtim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        st_ctim: timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
        __glibc_reserved4: 0,
        __glibc_reserved5: 0,
    };
    if lstat(SWITCH_FILE.as_ptr(), &raw mut st) != 0
        || !(st.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t)
        || st.st_size > (2i32 * NAVIGATION_LIMIT + 2i32) as __off_t
    {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    let mut record: *mut std::ffi::c_char = ::core::ptr::null_mut::<std::ffi::c_char>();
    let mut length: gsize = 0 as gsize;
    let mut read_0: gboolean = g_file_get_contents(
        SWITCH_FILE.as_ptr() as *const gchar,
        &raw mut record,
        &raw mut length,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    let _record = Release(record.cast(), g_free);
    g_unlink(SWITCH_FILE.as_ptr() as *const gchar);
    if read_0 == 0 || strlen(record) != length as size_t {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    let mut lines: GStrv =
        g_strsplit(record, b"\n\0" as *const u8 as *const gchar, 3 as gint) as GStrv;
    let _drop_lines = Release(lines.cast(), free_vec);
    if g_strv_length(lines as *mut *mut gchar) != 3 as guint
        || **lines.offset(2i32 as isize) as i32 != 0
    {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    let mut target_0: *mut std::ffi::c_char = navigation_path(*lines.offset(0i32 as isize));
    let _drop_target_0 = Release(target_0.cast(), g_free);
    if target_0.is_null() || strcmp(target_0, *lines.offset(0i32 as isize)) != 0 {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    remember_library(*lines.offset(1i32 as isize));
    return g_strdup_inline(target_0);
}
static mut controls: *mut Controls = ::core::ptr::null::<Controls>() as *mut Controls;
static mut editing: i32 = 0;
static mut profile_ready: gboolean = 0;
static mut page_top: i32 = BAR;
static mut ui_h: i32 = BAR;
static mut menu_open: i32 = 0;
static mut picker_open: i32 = 0;
static mut fullscreen: i32 = 0;
static mut pagebuf: *mut uint32_t = ::core::ptr::null::<uint32_t>() as *mut uint32_t;
static mut uibuf: *mut uint32_t = ::core::ptr::null::<uint32_t>() as *mut uint32_t;
static mut pick_y1: i32 = 0;
static mut pick_x0: i32 = 0;
static mut pick_x1: i32 = 0;
static mut pick_y0: i32 = 0;
unsafe extern "C" fn paint_label(
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut size: i32,
    mut style: i32,
    mut fg: i32,
    mut bg: i32,
    mut label: *const std::ffi::c_char,
) {
    let mut f: FT_Face = if style & 1i32 != 0 { bold } else { face };
    if style & 6i32 != 0 {
        let mut total: i32 = text_width(f, size, label);
        if style & 2i32 != 0 && total > width {
            if size > 28i32 && width > 300i32 {
                size = 28i32;
                total = text_width(f, size, label);
            }
            if total > width {
                let mut end: i32 = x + width;
                let mut limit: i32 = end
                    - text_width(
                        f,
                        size,
                        b"\xE2\x80\xA6\0" as *const u8 as *const std::ffi::c_char,
                    );
                text(f, size, x, y, label, fg, bg, limit);
                text(
                    f,
                    size,
                    limit,
                    y,
                    b"\xE2\x80\xA6\0" as *const u8 as *const std::ffi::c_char,
                    fg,
                    bg,
                    end,
                );
                return;
            }
        }
        if style & 2i32 != 0 && total < width {
            x += (width - total) / 2i32;
        }
        while style & 4i32 != 0 && total > width && *label as i32 != 0 {
            total -= glyph_advance(f, size, g_utf8_get_char(label as *const gchar) as u32);
            label = label.offset(
                *g_utf8_skip.offset(*(label as *const ::core::ffi::c_uchar) as isize) as i32
                    as isize,
            );
        }
    }
    text(f, size, x, y, label, fg, bg, x + width);
}
unsafe extern "C" fn draw_keyboard() {
    ks_keyboard(
        controls,
        canvas,
        LW,
        LH,
        Some(
            paint_label
                as unsafe extern "C" fn(
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    *const std::ffi::c_char,
                ) -> (),
        ),
    );
    present(0i32, LH - KB_H, LW, KB_H);
}
unsafe extern "C" fn show_keyboard(mut on: i32) {
    if on == kb_visible {
        return;
    }
    kb_visible = on;
    relayout();
    if on != 0 {
        draw_keyboard();
        webkit_web_view_evaluate_javascript(
            view,
            b"document.activeElement&&document.activeElement.scrollIntoView&&document.activeElement.scrollIntoView({block:'center'})\0"
                as *const u8 as *const std::ffi::c_char,
            -(1 as gssize),
            b"kosurf\0" as *const u8 as *const std::ffi::c_char,
            ::core::ptr::null::<std::ffi::c_char>(),
            ::core::ptr::null_mut::<GCancellable>(),
            None,
            NULL_0,
        );
    } else {
        compose(LH - KB_H, LH);
    };
}
unsafe extern "C" fn send_key(mut sym: uint32_t) {
    let mut e: wpe_input_keyboard_event = wpe_input_keyboard_event {
        time: now_ms() as uint32_t,
        key_code: sym,
        hardware_key_code: 0 as uint32_t,
        pressed: true_0 != 0,
        modifiers: 0 as uint32_t,
    };
    wpe_view_backend_dispatch_keyboard_event(vb, &raw mut e);
    e.pressed = false_0 != 0;
    wpe_view_backend_dispatch_keyboard_event(vb, &raw mut e);
}
static mut home_origin: gboolean = 0;
unsafe extern "C" fn go_to(mut in_0: *const std::ffi::c_char) {
    let mut uri: [std::ffi::c_char; 8200] = [0; 8200];
    if !strstr(in_0, b"://\0" as *const u8 as *const std::ffi::c_char).is_null()
        || strncmp(
            in_0,
            b"about:\0" as *const u8 as *const std::ffi::c_char,
            6 as size_t,
        ) == 0
    {
        snprintf(
            &raw mut uri as *mut std::ffi::c_char,
            ::core::mem::size_of::<[std::ffi::c_char; 8200]>() as size_t,
            b"%s\0" as *const u8 as *const std::ffi::c_char,
            in_0,
        );
    } else if !strchr(in_0, '.' as i32).is_null() && strchr(in_0, ' ' as i32).is_null() {
        snprintf(
            &raw mut uri as *mut std::ffi::c_char,
            ::core::mem::size_of::<[std::ffi::c_char; 8200]>() as size_t,
            b"https://%s\0" as *const u8 as *const std::ffi::c_char,
            in_0,
        );
    } else {
        let mut q: *mut std::ffi::c_char =
            g_uri_escape_string(in_0, ::core::ptr::null::<std::ffi::c_char>(), FALSE);
        snprintf(
            &raw mut uri as *mut std::ffi::c_char,
            ::core::mem::size_of::<[std::ffi::c_char; 8200]>() as size_t,
            b"https://duckduckgo.com/html/?q=%s\0" as *const u8 as *const std::ffi::c_char,
            q,
        );
        if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
            g_free_sized(
                q as gpointer,
                (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
            );
        } else {
            g_free(q as gpointer);
        };
    }
    navigate(&raw mut uri as *mut std::ffi::c_char);
}
unsafe extern "C" fn go_back() {
    if view.is_null() {
        return;
    }
    let mut history: *mut WebKitBackForwardList = webkit_web_view_get_back_forward_list(view);
    let mut back: *mut WebKitBackForwardListItem = webkit_back_forward_list_get_back_item(history);
    if !back.is_null() {
        if switch_browser(webkit_back_forward_list_item_get_uri(back) as *const std::ffi::c_char)
            == 0
        {
            webkit_web_view_go_back(view);
        }
    } else if home_origin != 0 && native_home == 0 {
        home_origin = FALSE as gboolean;
        webkit_web_view_load_uri(view, start_page as *const gchar);
    } else if artifact_requested != 0 {
        switch_browser(if !artifact_return.is_null() {
            artifact_return as *const std::ffi::c_char
        } else {
            start_page
        });
    }
}
unsafe extern "C" fn go_forward() {
    if view.is_null() {
        return;
    }
    let mut history: *mut WebKitBackForwardList = webkit_web_view_get_back_forward_list(view);
    let mut next: *mut WebKitBackForwardListItem =
        webkit_back_forward_list_get_forward_item(history);
    if !next.is_null()
        && switch_browser(webkit_back_forward_list_item_get_uri(next) as *const std::ffi::c_char)
            == 0
    {
        webkit_web_view_go_forward(view);
    }
}
static mut target: i32 = T_NONE as i32;
pub const FRAME_TOUCH_MS: i32 = 60i32;
static mut frame_timer: guint = 0;
static mut interactive_until: i64 = 0;
unsafe extern "C" fn input_feedback() {
    let mut now: i64 = now_ms();
    interactive_until = now + 400 as i64;
    if frame_timer == 0 {
        return;
    }
    let mut timer: *mut GSource =
        g_main_context_find_source_by_id(::core::ptr::null_mut::<GMainContext>(), frame_timer);
    let mut deadline: gint64 = (now as gint64 + FRAME_TOUCH_MS as gint64) * 1000 as gint64;
    if !timer.is_null() && g_source_get_ready_time(timer) > deadline {
        g_source_set_ready_time(timer, deadline);
    }
}
unsafe extern "C" fn frame_done(mut d: gpointer) -> gboolean {
    frame_timer = 0 as guint;
    wpe_view_backend_exportable_fdo_dispatch_frame_complete(exportable);
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn on_shm(
    mut data: *mut ::core::ffi::c_void,
    mut buffer: *mut wpe_fdo_shm_exported_buffer,
) {
    let mut delay: i32 = next_frame_delay(buffer);
    wpe_view_backend_exportable_fdo_dispatch_release_shm_exported_buffer(exportable, buffer);
    let fresh2 = frames;
    frames = frames + 1;
    if fresh2 == 0 {
        printf(
            b"%lld first frame\n\0" as *const u8 as *const std::ffi::c_char,
            now_ms(),
        );
    }
    if frame_timer == 0 {
        frame_timer = g_timeout_add(
            delay as guint,
            Some(frame_done as unsafe extern "C" fn(gpointer) -> gboolean),
            NULL_0,
        );
    }
}
static mut client: wpe_view_backend_exportable_fdo_client = unsafe {
    wpe_view_backend_exportable_fdo_client {
        export_buffer_resource: None,
        export_dmabuf_resource: None,
        export_shm_buffer: Some(
            on_shm
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *mut wpe_fdo_shm_exported_buffer,
                ) -> (),
        ),
        _wpe_reserved0: None,
        _wpe_reserved1: None,
    }
};
unsafe extern "C" fn send_touch_to(
    mut b: *mut wpe_view_backend,
    mut t: wpe_input_touch_event_type,
    mut x: i32,
    mut y: i32,
) {
    static mut pt: wpe_input_touch_event_raw = wpe_input_touch_event_raw {
        type_0: wpe_input_touch_event_type_null,
        time: 0,
        id: 0,
        x: 0,
        y: 0,
    };
    pt.type_0 = t;
    pt.time = now_ms() as uint32_t;
    pt.id = 0i32;
    pt.x = x as int32_t;
    pt.y = y as int32_t;
    let mut ev: wpe_input_touch_event = wpe_input_touch_event {
        touchpoints: &raw mut pt,
        touchpoints_length: 1 as uint64_t,
        type_0: t,
        id: 0 as int32_t,
        time: pt.time,
        modifiers: 0 as uint32_t,
    };
    wpe_view_backend_dispatch_touch_event(b, &raw mut ev);
}
unsafe extern "C" fn send_touch(mut t: wpe_input_touch_event_type, mut x: i32, mut y: i32) {
    send_touch_to(vb, t, x, y);
}
static mut focus_timer: guint = 0;
static mut focus_generation: guint = 0;
static mut focus_retries: guint = 0;
static mut tap_x: i32 = 0;
static mut tap_y: i32 = 0;
static mut dragged: i32 = 0;
unsafe extern "C" fn cancel_focus() {
    focus_generation = focus_generation.wrapping_add(1);
    focus_retries = 0 as guint;
    if focus_timer != 0 {
        g_source_remove(focus_timer);
        focus_timer = 0 as guint;
    }
}
unsafe extern "C" fn on_focus(mut o: *mut GObject, mut r: *mut GAsyncResult, mut d: gpointer) {
    let mut v: *mut JSCValue = webkit_web_view_evaluate_javascript_finish(
        o as *mut ::core::ffi::c_void as *mut WebKitWebView,
        r,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    if v.is_null() {
        return;
    }
    if d as guint == focus_generation && kb_visible == 0 {
        if jsc_value_to_boolean(v) != 0 {
            show_keyboard(1i32);
        } else {
            let fresh3 = focus_retries;
            focus_retries = focus_retries.wrapping_add(1);
            if fresh3 == 0 {
                focus_timer = g_timeout_add(
                    350 as guint,
                    Some(check_focus as unsafe extern "C" fn(gpointer) -> gboolean),
                    d,
                );
            }
        }
    }
    g_object_unref(v as gpointer);
}
unsafe extern "C" fn check_focus(mut d: gpointer) -> gboolean {
    focus_timer = 0 as guint;
    webkit_web_view_evaluate_javascript(
        view,
        b"(()=>{let e=document.activeElement;while(e&&e.shadowRoot&&e.shadowRoot.activeElement)e=e.shadowRoot.activeElement;return !!e&&(e.isContentEditable||e.tagName=='TEXTAREA'||(e.tagName=='INPUT'&&!/^(button|submit|checkbox|radio|range|color|file|image|reset|hidden)$/.test(e.type)))})()\0"
            as *const u8 as *const std::ffi::c_char,
        -(1 as gssize),
        b"kosurf\0" as *const u8 as *const std::ffi::c_char,
        ::core::ptr::null::<std::ffi::c_char>(),
        ::core::ptr::null_mut::<GCancellable>(),
        Some(
            on_focus
                as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> (),
        ),
        d,
    );
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn touch_down(mut x: i32, mut y: i32) {
    cancel_focus();
    tap_x = x;
    tap_y = y;
    dragged = 0i32;
    input_feedback();
    if ek.interaction.is_some() {
        ek.interaction.expect("non-null function pointer")(1i32, now_ms());
    }
    schedule_refresh();
    if profile_ready == 0 && native_home == 0 && selftest == 0 {
        target = T_NONE as i32;
        return;
    }
    if menu_open != 0 || y < ui_h {
        target = T_UI as i32;
    } else if kb_visible != 0 && y >= LH - KB_H {
        target = T_KEY as i32;
    } else {
        if native_home != 0 {
            target = T_HOME as i32;
            return;
        }
        target = T_VIEW as i32;
        send_touch(wpe_input_touch_event_type_down, x, y - page_top);
    };
}
unsafe extern "C" fn clamp_view_y(mut y: i32) -> i32 {
    if y < page_top {
        return 0i32;
    }
    if y >= page_top + view_h {
        return view_h - 1i32;
    }
    return y - page_top;
}
unsafe extern "C" fn touch_move(mut x: i32, mut y: i32) {
    if abs(x - tap_x) > 24i32 || abs(y - tap_y) > 24i32 {
        dragged = 1i32;
    }
    if target == T_VIEW as i32 {
        send_touch(wpe_input_touch_event_type_motion, x, clamp_view_y(y));
    }
}
unsafe extern "C" fn touch_up(mut x: i32, mut y: i32) {
    input_feedback();
    if ek.interaction.is_some() {
        ek.interaction.expect("non-null function pointer")(0i32, now_ms());
    }
    schedule_refresh();
    if target == T_HOME as i32 && native_home != 0 {
        if abs(y - tap_y) > 90i32 {
            home_event(0i32, 0i32, if y < tap_y { 1i32 } else { -(1i32) });
        } else if dragged == 0 && abs(x - tap_x) <= 24i32 && abs(y - tap_y) <= 24i32 {
            if fullscreen != 0 && tap_y < LH * 15i32 / 100i32 {
                set_fullscreen(0i32);
            } else {
                home_event(tap_x, tap_y - page_top, 0i32);
            }
        }
    } else if target == T_VIEW as i32 {
        send_touch(wpe_input_touch_event_type_up, x, clamp_view_y(y));
        let mut tap: i32 =
            (dragged == 0 && abs(x - tap_x) <= 24i32 && abs(y - tap_y) <= 24i32) as i32;
        if tap != 0 && fullscreen != 0 && tap_y < LH * 15i32 / 100i32 {
            set_fullscreen(0i32);
        } else if tap != 0 && kb_visible == 0 {
            focus_timer = g_timeout_add(
                180 as guint,
                Some(check_focus as unsafe extern "C" fn(gpointer) -> gboolean),
                focus_generation as gpointer,
            );
        }
    } else if target == T_UI as i32 {
        if dragged == 0 && abs(x - tap_x) <= 24i32 && abs(y - tap_y) <= 24i32 {
            native_tap(tap_x, tap_y);
        }
    } else if target == T_KEY as i32 && kb_visible != 0 && dragged == 0 {
        let mut sym: i32 = ks_key(controls, LW, LH, tap_x, tap_y);
        if sym < 0i32 {
            show_keyboard(0i32);
        } else {
            if sym > 0i32 {
                send_key((sym & 0xffff as i32) as uint32_t);
            }
            if kb_visible != 0 && (sym == 0 || sym > 0xffff as i32) {
                draw_keyboard();
            }
        }
    }
    target = T_NONE as i32;
}
static mut keys_fd: i32 = -(1i32);
static mut touch_fd: i32 = -(1i32);
static mut panel_touch: PanelTouchState = PanelTouchState {
    slot: 0,
    down: 0,
    was_down: 0,
    raw_x: 0,
    raw_y: 0,
};
static mut touch_cal: PanelTouchCalibration = PanelTouchCalibration {
    min_x: 0,
    min_y: 0,
    width: 1 as int32_t,
    height: 1 as int32_t,
    swap_xy: 0,
    mirror_x: 0,
    mirror_y: 0,
};
unsafe extern "C" fn on_touch(mut fd: gint, mut c: GIOCondition, mut d: gpointer) -> gboolean {
    let mut ev: [input_event; 64] = [input_event {
        time: timeval {
            tv_sec: 0,
            tv_usec: 0,
        },
        type_0: 0,
        code: 0,
        value: 0,
    }; 64];
    let mut n: ssize_t = read(
        fd as i32,
        &raw mut ev as *mut input_event as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[input_event; 64]>() as size_t,
    );
    let mut i: i32 = 0i32;
    while i < (n / ::core::mem::size_of::<input_event>() as ssize_t) as i32 {
        let mut p: PanelPoint = PanelPoint { x: 0, y: 0 };
        match kosurf_panel_touch(
            &raw mut panel_touch,
            &raw mut touch_cal,
            ev[i as usize].type_0 as uint16_t,
            ev[i as usize].code as uint16_t,
            ev[i as usize].value as int32_t,
            asleep as int32_t,
            PW as int32_t,
            PH as int32_t,
            rotation as int32_t,
            &raw mut p,
        ) {
            1 => {
                touch_down(p.x as i32, p.y as i32);
            }
            2 => {
                touch_move(p.x as i32, p.y as i32);
            }
            3 => {
                touch_up(p.x as i32, p.y as i32);
            }
            _ => {}
        }
        i += 1;
    }
    return G_SOURCE_CONTINUE;
}
unsafe extern "C" fn on_keys(mut fd: gint, mut c: GIOCondition, mut d: gpointer) -> gboolean {
    let mut ev: [input_event; 16] = [input_event {
        time: timeval {
            tv_sec: 0,
            tv_usec: 0,
        },
        type_0: 0,
        code: 0,
        value: 0,
    }; 16];
    let mut n: ssize_t = read(
        fd as i32,
        &raw mut ev as *mut input_event as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<[input_event; 16]>() as size_t,
    );
    let mut i: i32 = 0i32;
    while i < (n / ::core::mem::size_of::<input_event>() as ssize_t) as i32 {
        let mut action: i32 = kosurf_panel_button(
            ev[i as usize].type_0 as uint16_t,
            ev[i as usize].code as uint16_t,
            ev[i as usize].value as int32_t,
            asleep as int32_t,
        ) as i32;
        if action == PANEL_SENSOR as i32 {
            if fd == keys_fd {
                sensor_reported(ev[i as usize].value as i32);
            }
        } else if !(action == 0) {
            input_feedback();
            if !(menu_open != 0 || action == PANEL_KEY_PRESS as i32) {
                if native_home != 0 {
                    home_event(0i32, 0i32, action);
                } else {
                    send_key(
                        (if action == PANEL_PAGE_DOWN as i32 {
                            0xff56 as i32
                        } else {
                            0xff55 as i32
                        }) as uint32_t,
                    );
                }
            }
        }
        i += 1;
    }
    return G_SOURCE_CONTINUE;
}
unsafe extern "C" fn has_bit(mut bits: *const ::core::ffi::c_ulong, mut bit: i32) -> i32 {
    return (*bits.offset((bit as usize).wrapping_div(
        (8 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_long>() as usize),
    ) as isize)
        >> (bit as usize).wrapping_rem(
            (8 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_long>() as usize),
        )
        & 1 as ::core::ffi::c_ulong) as i32;
}
unsafe extern "C" fn open_input() {
    let mut dir: *mut DIR = opendir(b"/dev/input\0" as *const u8 as *const std::ffi::c_char);
    let mut ent: *mut dirent = ::core::ptr::null_mut::<dirent>();
    while !dir.is_null() && {
        ent = readdir(dir);
        !ent.is_null()
    } {
        if strncmp(
            &raw mut (*ent).d_name as *mut std::ffi::c_char,
            b"event\0" as *const u8 as *const std::ffi::c_char,
            5 as size_t,
        ) != 0
        {
            continue;
        }
        let mut path: [std::ffi::c_char; 300] = [0; 300];
        snprintf(
            &raw mut path as *mut std::ffi::c_char,
            ::core::mem::size_of::<[std::ffi::c_char; 300]>() as size_t,
            b"/dev/input/%s\0" as *const u8 as *const std::ffi::c_char,
            &raw mut (*ent).d_name as *mut std::ffi::c_char,
        );
        let mut fd: i32 = open(
            &raw mut path as *mut std::ffi::c_char,
            O_RDONLY | O_NONBLOCK | O_CLOEXEC,
        );
        if fd < 0i32 {
            continue;
        }
        let mut abs_0: [::core::ffi::c_ulong; 3] = [0i32 as ::core::ffi::c_ulong, 0, 0];
        let mut key: [::core::ffi::c_ulong; 25] = [
            0i32 as ::core::ffi::c_ulong,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ];
        let mut name: [std::ffi::c_char; 64] = ::core::mem::transmute::<
            [u8; 64],
            [std::ffi::c_char; 64],
        >(
            *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        );
        ioctl(
            fd,
            ((2 as usize) << _IOC_DIRSHIFT
                | (('E' as i32) << _IOC_TYPESHIFT) as usize
                | ((0x6 as i32) << _IOC_NRSHIFT) as usize
                | (::core::mem::size_of::<[std::ffi::c_char; 64]>() as usize) << _IOC_SIZESHIFT)
                as ::core::ffi::c_ulong,
            &raw mut name as *mut std::ffi::c_char,
        );
        ioctl(
            fd,
            ((2 as usize) << _IOC_DIRSHIFT
                | (('E' as i32) << _IOC_TYPESHIFT) as usize
                | ((0x20 as i32 + 0x3 as i32) << _IOC_NRSHIFT) as usize
                | (::core::mem::size_of::<[::core::ffi::c_ulong; 3]>() as usize) << _IOC_SIZESHIFT)
                as ::core::ffi::c_ulong,
            &raw mut abs_0 as *mut ::core::ffi::c_ulong,
        );
        ioctl(
            fd,
            ((2 as usize) << _IOC_DIRSHIFT
                | (('E' as i32) << _IOC_TYPESHIFT) as usize
                | ((0x20 as i32 + 0x1 as i32) << _IOC_NRSHIFT) as usize
                | (::core::mem::size_of::<[::core::ffi::c_ulong; 25]>() as usize) << _IOC_SIZESHIFT)
                as ::core::ffi::c_ulong,
            &raw mut key as *mut ::core::ffi::c_ulong,
        );
        if touch_fd < 0i32
            && has_bit(
                &raw mut abs_0 as *mut ::core::ffi::c_ulong,
                ABS_MT_POSITION_X,
            ) != 0
        {
            let mut ax: input_absinfo = input_absinfo {
                value: 0,
                minimum: 0,
                maximum: 0,
                fuzz: 0,
                flat: 0,
                resolution: 0,
            };
            let mut ay: input_absinfo = input_absinfo {
                value: 0,
                minimum: 0,
                maximum: 0,
                fuzz: 0,
                flat: 0,
                resolution: 0,
            };
            if ioctl(
                fd,
                ((2 as usize) << _IOC_DIRSHIFT
                    | (('E' as i32) << _IOC_TYPESHIFT) as usize
                    | ((0x40 as i32 + 0x35 as i32) << _IOC_NRSHIFT) as usize
                    | (::core::mem::size_of::<input_absinfo>() as usize) << _IOC_SIZESHIFT)
                    as ::core::ffi::c_ulong,
                &raw mut ax,
            ) < 0i32
                || ioctl(
                    fd,
                    ((2 as usize) << _IOC_DIRSHIFT
                        | (('E' as i32) << _IOC_TYPESHIFT) as usize
                        | ((0x40 as i32 + 0x36 as i32) << _IOC_NRSHIFT) as usize
                        | (::core::mem::size_of::<input_absinfo>() as usize) << _IOC_SIZESHIFT)
                        as ::core::ffi::c_ulong,
                    &raw mut ay,
                ) < 0i32
            {
                close(fd);
            } else {
                touch_cal.min_x = ax.minimum as int32_t;
                touch_cal.min_y = ay.minimum as int32_t;
                touch_cal.width = (ax.maximum as i32 - ax.minimum as i32 + 1i32) as int32_t;
                touch_cal.height = (ay.maximum as i32 - ay.minimum as i32 + 1i32) as int32_t;
                touch_cal.swap_xy = ((touch_cal.width > touch_cal.height) as i32
                    != (PW > PH) as i32) as i32 as int32_t;
                let mut q: *const std::ffi::c_char =
                    getenv(b"KOSURF_TOUCH\0" as *const u8 as *const std::ffi::c_char);
                if !q.is_null()
                    && !strstr(q, b"noswap\0" as *const u8 as *const std::ffi::c_char).is_null()
                {
                    touch_cal.swap_xy = 0i32 as int32_t;
                } else if !q.is_null()
                    && !strstr(q, b"swap\0" as *const u8 as *const std::ffi::c_char).is_null()
                {
                    touch_cal.swap_xy = 1i32 as int32_t;
                }
                touch_cal.mirror_x = (!q.is_null()
                    && !strstr(q, b"mirror-x\0" as *const u8 as *const std::ffi::c_char).is_null())
                    as i32 as int32_t;
                touch_cal.mirror_y = (!q.is_null()
                    && !strstr(q, b"mirror-y\0" as *const u8 as *const std::ffi::c_char).is_null())
                    as i32 as int32_t;
                ioctl(fd, EVIOCGRAB as ::core::ffi::c_ulong, 1i32);
                touch_fd = fd;
                g_unix_fd_add(
                    fd as gint,
                    G_IO_IN,
                    Some(
                        on_touch as unsafe extern "C" fn(gint, GIOCondition, gpointer) -> gboolean,
                    ),
                    NULL_0,
                );
                printf(
                    b"touch: %s %dx%d swap=%d mirror=%d,%d\n\0" as *const u8
                        as *const std::ffi::c_char,
                    &raw mut name as *mut std::ffi::c_char,
                    touch_cal.width,
                    touch_cal.height,
                    touch_cal.swap_xy,
                    touch_cal.mirror_x,
                    touch_cal.mirror_y,
                );
            }
        } else if keys_fd < 0i32
            && (has_bit(&raw mut key as *mut ::core::ffi::c_ulong, KEY_PAGEDOWN) != 0
                || has_bit(&raw mut key as *mut ::core::ffi::c_ulong, KEY_F23) != 0
                || has_bit(&raw mut key as *mut ::core::ffi::c_ulong, KEY_F24) != 0
                || strcmp(
                    &raw mut name as *mut std::ffi::c_char,
                    b"gpio-keys\0" as *const u8 as *const std::ffi::c_char,
                ) == 0)
        {
            ioctl(fd, EVIOCGRAB as ::core::ffi::c_ulong, 1i32);
            keys_fd = fd;
            g_unix_fd_add(
                fd as gint,
                G_IO_IN,
                Some(on_keys as unsafe extern "C" fn(gint, GIOCondition, gpointer) -> gboolean),
                NULL_0,
            );
        } else {
            close(fd);
        }
    }
    if !dir.is_null() {
        closedir(dir);
    }
}
static mut refresh_timer: guint = 0;
static mut refresh_due: i64 = 0;
unsafe extern "C" fn tick(mut d: gpointer) -> gboolean {
    refresh_timer = 0 as guint;
    if ek.tick.is_some() && asleep == 0 {
        ek.tick.expect("non-null function pointer")(now_ms());
    }
    schedule_refresh();
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn schedule_refresh() {
    let mut now: i64 = now_ms();
    let mut delay: i32 = if asleep != 0 || ek.tick.is_none() {
        -(1i32)
    } else if ek.next_ms.is_some() {
        ek.next_ms.expect("non-null function pointer")(now)
    } else {
        100i32
    };
    if refresh_timer != 0 {
        if delay >= 0i32 && refresh_due <= now + delay as i64 {
            return;
        }
        g_source_remove(refresh_timer);
        refresh_timer = 0 as guint;
    }
    if delay >= 0i32 {
        refresh_due = now + delay as i64;
        refresh_timer = g_timeout_add(
            (if 1i32 > delay { 1i32 } else { delay }) as guint,
            Some(tick as unsafe extern "C" fn(gpointer) -> gboolean),
            NULL_0,
        );
    }
}
unsafe extern "C" fn alloc_canvas() {
    let mut land: i32 = (rotation == 90i32 || rotation == 270i32) as i32;
    LW = if land != 0 { PH } else { PW };
    LH = if land != 0 { PW } else { PH };
    if !canvas.is_null() && canvas != fb as *mut uint32_t {
        free(canvas as *mut ::core::ffi::c_void);
    }
    canvas = (if rotation != 0 || fb_stride != PW * 4i32 {
        calloc((LW as size_t).wrapping_mul(LH as size_t), 4 as size_t)
    } else {
        fb as *mut uint32_t as *mut ::core::ffi::c_void
    }) as *mut uint32_t;
    free(pagebuf as *mut ::core::ffi::c_void);
    if !controls.is_null() {
        ks_invalidate(controls);
    }
    free(uibuf as *mut ::core::ffi::c_void);
    pagebuf = malloc(
        (LW as size_t)
            .wrapping_mul(LH as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut uint32_t;
    memset(
        pagebuf as *mut ::core::ffi::c_void,
        0xff as i32,
        (LW as size_t)
            .wrapping_mul(LH as size_t)
            .wrapping_mul(4 as size_t),
    );
    uibuf = calloc((LW as size_t).wrapping_mul(LH as size_t), 4 as size_t) as *mut uint32_t;
}
unsafe extern "C" fn open_screen() {
    if selftest != 0 {
        fb = calloc(
            1 as size_t,
            (fb_stride as size_t).wrapping_mul(PH as size_t),
        ) as *mut uint8_t;
        alloc_canvas();
        return;
    }
    fb_fd = open(
        b"/dev/fb0\0" as *const u8 as *const std::ffi::c_char,
        O_RDWR | O_CLOEXEC,
    );
    let mut var: fb_var_screeninfo = fb_var_screeninfo {
        xres: 0,
        yres: 0,
        xres_virtual: 0,
        yres_virtual: 0,
        xoffset: 0,
        yoffset: 0,
        bits_per_pixel: 0,
        grayscale: 0,
        red: fb_bitfield {
            offset: 0,
            length: 0,
            msb_right: 0,
        },
        green: fb_bitfield {
            offset: 0,
            length: 0,
            msb_right: 0,
        },
        blue: fb_bitfield {
            offset: 0,
            length: 0,
            msb_right: 0,
        },
        transp: fb_bitfield {
            offset: 0,
            length: 0,
            msb_right: 0,
        },
        nonstd: 0,
        activate: 0,
        height: 0,
        width: 0,
        accel_flags: 0,
        pixclock: 0,
        left_margin: 0,
        right_margin: 0,
        upper_margin: 0,
        lower_margin: 0,
        hsync_len: 0,
        vsync_len: 0,
        sync: 0,
        vmode: 0,
        rotate: 0,
        colorspace: 0,
        reserved: [0; 4],
    };
    let mut fix: fb_fix_screeninfo = fb_fix_screeninfo {
        id: [0; 16],
        smem_start: 0,
        smem_len: 0,
        type_0: 0,
        type_aux: 0,
        visual: 0,
        xpanstep: 0,
        ypanstep: 0,
        ywrapstep: 0,
        line_length: 0,
        mmio_start: 0,
        mmio_len: 0,
        accel: 0,
        capabilities: 0,
        reserved: [0; 2],
    };
    if fb_fd < 0i32
        || ioctl(
            fb_fd,
            FBIOGET_VSCREENINFO as ::core::ffi::c_ulong,
            &raw mut var,
        ) != 0
        || ioctl(
            fb_fd,
            FBIOGET_FSCREENINFO as ::core::ffi::c_ulong,
            &raw mut fix,
        ) != 0
    {
        perror(b"fb0\0" as *const u8 as *const std::ffi::c_char);
        exit(5i32);
    }
    if var.xres != PW as __u32 || var.yres != PH as __u32 || var.bits_per_pixel != 32 as __u32 {
        fprintf(
            stderr,
            b"unexpected framebuffer %ux%u@%u\n\0" as *const u8 as *const std::ffi::c_char,
            var.xres,
            var.yres,
            var.bits_per_pixel,
        );
        exit(5i32);
    }
    fb_stride = fix.line_length as i32;
    let mut map: *mut uint8_t = mmap(
        NULL_0,
        fix.smem_len as size_t,
        PROT_READ | PROT_WRITE,
        MAP_SHARED,
        fb_fd,
        0 as __off_t,
    ) as *mut uint8_t;
    if map == MAP_FAILED as *mut uint8_t {
        perror(b"mmap\0" as *const u8 as *const std::ffi::c_char);
        exit(5i32);
    }
    fb = map
        .offset((var.yoffset as size_t).wrapping_mul(fb_stride as size_t) as isize)
        .offset((var.xoffset as size_t).wrapping_mul(4 as size_t) as isize);
    alloc_canvas();
    let mut lib: *mut ::core::ffi::c_void = dlopen(
        b"/opt/kosurf/libkosurf-eink.so\0" as *const u8 as *const std::ffi::c_char,
        RTLD_NOW,
    );
    if !lib.is_null() {
        ek.open = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "C" fn(i32) -> i32>,
        >(dlsym(
            lib,
            b"kosurf_eink_open\0" as *const u8 as *const std::ffi::c_char,
        ));
        ek.damage = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "C" fn(i32, i32, i32, i32, i64) -> ()>,
        >(dlsym(
            lib,
            b"kosurf_eink_damage\0" as *const u8 as *const std::ffi::c_char,
        ));
        ek.interaction = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "C" fn(i32, i64) -> ()>,
        >(dlsym(
            lib,
            b"kosurf_eink_interaction\0" as *const u8 as *const std::ffi::c_char,
        ));
        ek.next_ms = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "C" fn(i64) -> i32>,
        >(dlsym(
            lib,
            b"kosurf_eink_next_ms\0" as *const u8 as *const std::ffi::c_char,
        ));
        ek.tick = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "C" fn(i64) -> ()>,
        >(dlsym(
            lib,
            b"kosurf_eink_tick\0" as *const u8 as *const std::ffi::c_char,
        ));
        ek.clean = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "C" fn(i32) -> ()>,
        >(dlsym(
            lib,
            b"kosurf_eink_clean\0" as *const u8 as *const std::ffi::c_char,
        ));
        ek.close = ::core::mem::transmute::<
            *mut ::core::ffi::c_void,
            Option<unsafe extern "C" fn() -> ()>,
        >(dlsym(
            lib,
            b"kosurf_eink_close\0" as *const u8 as *const std::ffi::c_char,
        ));
        if ek.open.is_none() || ek.open.expect("non-null function pointer")(fb_fd) < 0i32 {
            fprintf(
                stderr,
                b"E Ink library did not open\n\0" as *const u8 as *const std::ffi::c_char,
            );
            memset(
                &raw mut ek as *mut ::core::ffi::c_void,
                0i32,
                ::core::mem::size_of::<C2RustUnnamed_1>() as size_t,
            );
        }
    } else {
        fprintf(
            stderr,
            b"no E Ink library: %s\n\0" as *const u8 as *const std::ffi::c_char,
            dlerror(),
        );
    };
}
unsafe extern "C" fn goodbye() {
    if selftest != 0 || fb.is_null() {
        return;
    }
    fill(0i32, 0i32, LW, LH, 255i32);
    text_centered(
        bold,
        44i32,
        0i32,
        LH / 2i32 - 40i32,
        LW,
        80i32,
        b"Closing KOSurf\0" as *const u8 as *const std::ffi::c_char,
        0i32,
        255i32,
    );
    present(0i32, 0i32, LW, LH);
    if ek.clean.is_some() {
        ek.clean.expect("non-null function pointer")(1i32);
        ek.close.expect("non-null function pointer")();
    }
}
unsafe extern "C" fn query_may_hold_secrets(mut query: *const std::ffi::c_char) -> gboolean {
    static mut secret_name: *const std::ffi::c_char = b"(?i)(code|token|secret|auth|session|sid|key|pass|otp|nonce|state|sig|ticket|mail|jwt|bearer|credential|saml|assert|response|grant|access|refresh|login|user)\0"
        as *const u8 as *const std::ffi::c_char;
    let mut params: GStrv = g_regex_split_simple(
        b"[&;]\0" as *const u8 as *const gchar,
        query as *const gchar,
        G_REGEX_DEFAULT,
        G_REGEX_MATCH_DEFAULT,
    ) as GStrv;
    let _drop_params = Release(params.cast(), free_vec);
    let mut i: i32 = 0i32;
    while !(*params.offset(i as isize)).is_null() {
        let mut eq: *const std::ffi::c_char = strchr(*params.offset(i as isize), '=' as i32);
        let mut raw: *mut std::ffi::c_char = if !eq.is_null() {
            g_strndup(
                *params.offset(i as isize),
                eq.offset_from(*params.offset(i as isize)) as i32 as gsize,
            ) as *mut std::ffi::c_char
        } else {
            g_strdup_inline(*params.offset(i as isize))
        };
        let _drop_raw = Release(raw.cast(), g_free);
        let mut c: *mut std::ffi::c_char = raw;
        while *c != 0 {
            if *c as i32 == '+' as i32 {
                *c = ' ' as i32 as std::ffi::c_char;
            }
            c = c.offset(1);
        }
        let mut name: *mut std::ffi::c_char =
            g_uri_unescape_string(raw, ::core::ptr::null::<std::ffi::c_char>());
        let _drop_name = Release(name.cast(), g_free);
        if name.is_null()
            || g_regex_match_simple(
                secret_name as *const gchar,
                name,
                G_REGEX_DEFAULT,
                G_REGEX_MATCH_DEFAULT,
            ) != 0
            || !eq.is_null() && strlen(eq.offset(1i32 as isize)) > 128 as size_t
        {
            return TRUE;
        }
        i += 1;
    }
    return FALSE;
}
unsafe extern "C" fn resume_address(mut uri: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    if uri.is_null()
        || strlen(uri) > 2048 as size_t
        || !strpbrk(uri, b"\r\n\0" as *const u8 as *const std::ffi::c_char).is_null()
        || !((if 0 != 0 {
            ({
                let _str: *const std::ffi::c_char = uri;
                let _prefix: *const std::ffi::c_char =
                    b"https://\0" as *const u8 as *const std::ffi::c_char;
                let mut _result: gboolean = FALSE;
                if _str.is_null() || _prefix.is_null() {
                    _result = g_str_has_prefix(_str as *const gchar, _prefix as *const gchar);
                } else {
                    let _str_len: size_t =
                        strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                    let _prefix_len: size_t =
                        strlen(_prefix.offset(_prefix.is_null() as i32 as isize)) as size_t;
                    if _str_len >= _prefix_len {
                        _result = (memcmp(
                            _str.offset(_str.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _prefix.offset(_prefix.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _prefix_len,
                        ) == 0i32) as i32 as gboolean;
                    }
                }
                _result
            })
        } else {
            g_str_has_prefix(
                uri as *const gchar,
                b"https://\0" as *const u8 as *const gchar,
            )
        }) != 0
            || (if 0 != 0 {
                ({
                    let _str: *const std::ffi::c_char = uri;
                    let _prefix: *const std::ffi::c_char =
                        b"http://\0" as *const u8 as *const std::ffi::c_char;
                    let mut _result: gboolean = FALSE;
                    if _str.is_null() || _prefix.is_null() {
                        _result = g_str_has_prefix(_str as *const gchar, _prefix as *const gchar);
                    } else {
                        let _str_len: size_t =
                            strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                        let _prefix_len: size_t =
                            strlen(_prefix.offset(_prefix.is_null() as i32 as isize)) as size_t;
                        if _str_len >= _prefix_len {
                            _result = (memcmp(
                                _str.offset(_str.is_null() as i32 as isize)
                                    as *const ::core::ffi::c_void,
                                _prefix.offset(_prefix.is_null() as i32 as isize)
                                    as *const ::core::ffi::c_void,
                                _prefix_len,
                            ) == 0i32) as i32 as gboolean;
                        }
                    }
                    _result
                })
            } else {
                g_str_has_prefix(
                    uri as *const gchar,
                    b"http://\0" as *const u8 as *const gchar,
                )
            }) != 0)
    {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    let mut u: *mut GUri = g_uri_parse(
        uri as *const gchar,
        G_URI_FLAGS_ENCODED,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    let _drop_u = Release(u.cast(), unref_uri);
    if u.is_null() || !g_uri_get_userinfo(u).is_null() || g_uri_get_host(u).is_null() {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    let mut query: *const std::ffi::c_char = g_uri_get_query(u) as *const std::ffi::c_char;
    let mut fragment: *const std::ffi::c_char = g_uri_get_fragment(u) as *const std::ffi::c_char;
    let mut base: size_t = strcspn(uri, b"?#\0" as *const u8 as *const std::ffi::c_char) as size_t;
    if query.is_null() && fragment.is_null() {
        return g_strdup_inline(uri);
    }
    static mut auth_path: *const std::ffi::c_char = b"(?i)(log-?in|log-?out|sign-?in|sign-?up|oauth|/auth|callback|verify|magic|challenge|/sso|saml|password|reset|confirm|token|acs)\0"
        as *const u8 as *const std::ffi::c_char;
    let mut head: *mut std::ffi::c_char =
        g_strndup(uri as *const gchar, base as gsize) as *mut std::ffi::c_char;
    let _drop_head = Release(head.cast(), g_free);
    if g_regex_match_simple(
        auth_path as *const gchar,
        g_uri_get_path(u),
        G_REGEX_DEFAULT,
        G_REGEX_MATCH_DEFAULT,
    ) != 0
        || !query.is_null() && query_may_hold_secrets(query) != 0
        || !fragment.is_null()
            && !strpbrk(fragment, b"=&\0" as *const u8 as *const std::ffi::c_char).is_null()
    {
        return g_strdup_inline(head);
    }
    return g_strdup_inline(uri);
}
static mut resume_failures: i32 = 0;
unsafe extern "C" fn check_resume_addresses() -> i32 {
    let mut long_value: *mut std::ffi::c_char =
        g_strnfill(200 as gsize, 'x' as i32 as gchar) as *mut std::ffi::c_char;
    let _drop_long_value = Release(long_value.cast(), g_free);
    let mut long_uri: *mut std::ffi::c_char = g_strdup_printf(
        b"https://example.com/p?q=%s\0" as *const u8 as *const gchar,
        long_value,
    ) as *mut std::ffi::c_char;
    let _drop_long_uri = Release(long_uri.cast(), g_free);
    let cases: [C2RustUnnamed_5; 13] = [
        C2RustUnnamed_5 {
            in_0: b"https://example.com/wiki/Page\0" as *const u8 as *const std::ffi::c_char,
            out: b"https://example.com/wiki/Page\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://example.com/search?q=kobo+browser#top\0" as *const u8
                as *const std::ffi::c_char,
            out: b"https://example.com/search?q=kobo+browser#top\0" as *const u8
                as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://example.com/a?SAMLResponse=PHNhbWxwOlJlc3BvbnNl\0" as *const u8
                as *const std::ffi::c_char,
            out: b"https://example.com/a\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://example.com/a?%53AMLResponse=PHNhbWxw\0" as *const u8
                as *const std::ffi::c_char,
            out: b"https://example.com/a\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://example.com/a?RelayState=abc&page=2\0" as *const u8
                as *const std::ffi::c_char,
            out: b"https://example.com/a\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://example.com/a?%73ession=1\0" as *const u8 as *const std::ffi::c_char,
            out: b"https://example.com/a\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://example.com/a?bad%ZZname=1\0" as *const u8 as *const std::ffi::c_char,
            out: ::core::ptr::null::<std::ffi::c_char>(),
        },
        C2RustUnnamed_5 {
            in_0: b"https://idp.example.com/saml2/acs?page=1\0" as *const u8
                as *const std::ffi::c_char,
            out: b"https://idp.example.com/saml2/acs\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://example.com/cb?code=abc\0" as *const u8 as *const std::ffi::c_char,
            out: b"https://example.com/cb\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://example.com/p#access_token=abc\0" as *const u8
                as *const std::ffi::c_char,
            out: b"https://example.com/p\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: long_uri,
            out: b"https://example.com/p\0" as *const u8 as *const std::ffi::c_char,
        },
        C2RustUnnamed_5 {
            in_0: b"https://user:pw@example.com/\0" as *const u8 as *const std::ffi::c_char,
            out: ::core::ptr::null::<std::ffi::c_char>(),
        },
        C2RustUnnamed_5 {
            in_0: b"file:///etc/passwd\0" as *const u8 as *const std::ffi::c_char,
            out: ::core::ptr::null::<std::ffi::c_char>(),
        },
    ];
    let mut failed: i32 = 0i32;
    let mut i: size_t = 0 as size_t;
    while i
        < (::core::mem::size_of::<[C2RustUnnamed_5; 13]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_5>() as usize)
    {
        let mut got: *mut std::ffi::c_char = resume_address(cases[i as usize].in_0);
        let _drop_got = Release(got.cast(), g_free);
        if g_strcmp0(got, cases[i as usize].out) != 0 {
            failed += 1;
            printf(
                b"self-test resume address FAIL %s -> %s\n\0" as *const u8
                    as *const std::ffi::c_char,
                cases[i as usize].in_0,
                if !got.is_null() {
                    got as *const std::ffi::c_char
                } else {
                    b"(none)\0" as *const u8 as *const std::ffi::c_char
                },
            );
        }
        i = i.wrapping_add(1);
    }
    printf(
        b"self-test resume addresses: %d of %d right\n\0" as *const u8 as *const std::ffi::c_char,
        (::core::mem::size_of::<[C2RustUnnamed_5; 13]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_5>() as usize) as i32
            - failed,
        (::core::mem::size_of::<[C2RustUnnamed_5; 13]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_5>() as usize) as i32,
    );
    return failed;
}
unsafe extern "C" fn write_handoff() {
    let mut path: [std::ffi::c_char; 512] = [0; 512];
    let mut tmp: [std::ffi::c_char; 520] = [0; 520];
    snprintf(
        &raw mut path as *mut std::ffi::c_char,
        ::core::mem::size_of::<[std::ffi::c_char; 512]>() as size_t,
        b"%s/handoff\0" as *const u8 as *const std::ffi::c_char,
        home,
    );
    snprintf(
        &raw mut tmp as *mut std::ffi::c_char,
        ::core::mem::size_of::<[std::ffi::c_char; 520]>() as size_t,
        b"%s.new\0" as *const u8 as *const std::ffi::c_char,
        &raw mut path as *mut std::ffi::c_char,
    );
    let mut f: *mut FILE = fopen(
        &raw mut tmp as *mut std::ffi::c_char,
        b"w\0" as *const u8 as *const std::ffi::c_char,
    ) as *mut FILE;
    if f.is_null() {
        return;
    }
    let mut uri: *const std::ffi::c_char = if !view.is_null() {
        webkit_web_view_get_uri(view) as *const std::ffi::c_char
    } else {
        ::core::ptr::null::<std::ffi::c_char>()
    };
    fprintf(
        f,
        b"reason=%s\n\0" as *const u8 as *const std::ffi::c_char,
        quit_reason,
    );
    let mut resume: *mut std::ffi::c_char = if artifact_mode == 0 || is_artifact_url(uri) != 0 {
        resume_address(uri)
    } else {
        ::core::ptr::null_mut::<std::ffi::c_char>()
    };
    let _drop_resume = Release(resume.cast(), g_free);
    if !resume.is_null() {
        fprintf(
            f,
            b"url=%s\n\0" as *const u8 as *const std::ffi::c_char,
            resume,
        );
    }
    if fclose(f) == 0i32 {
        rename(
            &raw mut tmp as *mut std::ffi::c_char,
            &raw mut path as *mut std::ffi::c_char,
        );
    }
}
pub const RETRY_PRESSES: i32 = 2i32;
pub const RETRY_CHECKS: i32 = 30i32;
static mut retry_presses: u32 = 0;
unsafe extern "C" fn stop_retrying() {
    if !retry_uri.is_null() {
        if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
            g_free_sized(
                retry_uri as gpointer,
                (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
            );
        } else {
            g_free(retry_uri as gpointer);
        };
    }
    retry_uri = ::core::ptr::null_mut::<std::ffi::c_char>();
    if retry_timer != 0 {
        g_source_remove(retry_timer);
        retry_timer = 0 as guint;
    }
}
unsafe extern "C" fn retry_result(
    mut object: *mut GObject,
    mut result: *mut GAsyncResult,
    mut data: gpointer,
) {
    let mut page: *mut WebKitWebView = object as *mut ::core::ffi::c_void as *mut WebKitWebView;
    let mut pressed: *mut JSCValue = webkit_web_view_evaluate_javascript_finish(
        page,
        result,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    let _drop_pressed = Release(pressed.cast(), g_object_unref);
    if switching != 0
        || retry_uri.is_null()
        || g_strcmp0(
            retry_uri,
            webkit_web_view_get_uri(page) as *const std::ffi::c_char,
        ) != 0
        || pressed.is_null()
        || jsc_value_is_boolean(pressed) == 0
        || jsc_value_to_boolean(pressed) == 0
    {
        return;
    }
    retry_presses = retry_presses.wrapping_add(1);
    retry_checks = 0 as u32;
    fprintf(
        stderr,
        b"artifact: pressed Try again after a load error (%u of %d)\n\0" as *const u8
            as *const std::ffi::c_char,
        retry_presses,
        RETRY_PRESSES,
    );
    if retry_presses >= RETRY_PRESSES as u32 {
        stop_retrying();
    }
}
unsafe extern "C" fn check_artifact_error(mut data: gpointer) -> gboolean {
    if switching != 0
        || retry_uri.is_null()
        || g_strcmp0(
            retry_uri,
            webkit_web_view_get_uri(view) as *const std::ffi::c_char,
        ) != 0
        || {
            let fresh1 = retry_checks;
            retry_checks = retry_checks.wrapping_add(1);
            fresh1 >= RETRY_CHECKS as u32
        }
    {
        retry_timer = 0 as guint;
        if !retry_uri.is_null() {
            if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
                g_free_sized(
                    retry_uri as gpointer,
                    (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
                );
            } else {
                g_free(retry_uri as gpointer);
            };
        }
        retry_uri = ::core::ptr::null_mut::<std::ffi::c_char>();
        return G_SOURCE_REMOVE;
    }
    static mut script: [std::ffi::c_char; 403] = unsafe {
        ::core::mem::transmute::<
            [u8; 403],
            [std::ffi::c_char; 403],
        >(
            *b"(() => { const text = document.body?.innerText; if (!text) return false; const lines = text.split('\\n').map(line => line.trim()); if (!lines.some(line => /^Couldn['\\u2019]t load artifact[.]?$/.test(line)))  return false; const button = [...document.querySelectorAll('button')]  .find(b => b.textContent.trim() === 'Try again' && !b.disabled); if (!button) return false; button.click(); return true;})()\0",
        )
    };
    webkit_web_view_evaluate_javascript(
        view,
        &raw const script as *const std::ffi::c_char,
        -(1 as gssize),
        b"kosurf-artifact\0" as *const u8 as *const std::ffi::c_char,
        ::core::ptr::null::<std::ffi::c_char>(),
        ::core::ptr::null_mut::<GCancellable>(),
        Some(retry_result as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> ()),
        NULL_0,
    );
    return G_SOURCE_CONTINUE;
}
static mut article_script: *mut std::ffi::c_char =
    ::core::ptr::null::<std::ffi::c_char>() as *mut std::ffi::c_char;
static mut article_on: i32 = 0;
static mut orientation_mode: *const std::ffi::c_char =
    b"auto\0" as *const u8 as *const std::ffi::c_char;
static mut sensed: i32 = -(1i32);
static mut pending_sensed: i32 = -(1i32);
static mut settle_timer: guint = 0;
unsafe extern "C" fn save_setting(
    mut name: *const std::ffi::c_char,
    mut value: *const std::ffi::c_char,
) {
    let mut path: *mut std::ffi::c_char =
        g_build_filename(home as *const gchar, name, NULL_0) as *mut std::ffi::c_char;
    let _drop_path = Release(path.cast(), g_free);
    g_file_set_contents(
        path,
        value as *const gchar,
        -(1 as gssize),
        ::core::ptr::null_mut::<*mut GError>(),
    );
}
unsafe extern "C" fn read_setting(mut name: *const std::ffi::c_char) -> *mut std::ffi::c_char {
    let mut path: *mut std::ffi::c_char =
        g_build_filename(home as *const gchar, name, NULL_0) as *mut std::ffi::c_char;
    let _drop_path = Release(path.cast(), g_free);
    let mut value: *mut std::ffi::c_char = ::core::ptr::null_mut::<std::ffi::c_char>();
    if g_file_get_contents(
        path,
        &raw mut value,
        ::core::ptr::null_mut::<gsize>(),
        ::core::ptr::null_mut::<*mut GError>(),
    ) == 0
    {
        return ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    return g_strchomp(g_strchug(value as *mut gchar)) as *mut std::ffi::c_char;
}
unsafe extern "C" fn article_applies(mut uri: *const std::ffi::c_char) -> i32 {
    return (!uri.is_null()
        && ((if 0 != 0 {
            ({
                let _str: *const std::ffi::c_char = uri;
                let _prefix: *const std::ffi::c_char =
                    b"https://\0" as *const u8 as *const std::ffi::c_char;
                let mut _result: gboolean = FALSE;
                if _str.is_null() || _prefix.is_null() {
                    _result = g_str_has_prefix(_str as *const gchar, _prefix as *const gchar);
                } else {
                    let _str_len: size_t =
                        strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                    let _prefix_len: size_t =
                        strlen(_prefix.offset(_prefix.is_null() as i32 as isize)) as size_t;
                    if _str_len >= _prefix_len {
                        _result = (memcmp(
                            _str.offset(_str.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _prefix.offset(_prefix.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _prefix_len,
                        ) == 0i32) as i32 as gboolean;
                    }
                }
                _result
            })
        } else {
            g_str_has_prefix(
                uri as *const gchar,
                b"https://\0" as *const u8 as *const gchar,
            )
        }) != 0
            || (if 0 != 0 {
                ({
                    let _str: *const std::ffi::c_char = uri;
                    let _prefix: *const std::ffi::c_char =
                        b"http://\0" as *const u8 as *const std::ffi::c_char;
                    let mut _result: gboolean = FALSE;
                    if _str.is_null() || _prefix.is_null() {
                        _result = g_str_has_prefix(_str as *const gchar, _prefix as *const gchar);
                    } else {
                        let _str_len: size_t =
                            strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                        let _prefix_len: size_t =
                            strlen(_prefix.offset(_prefix.is_null() as i32 as isize)) as size_t;
                        if _str_len >= _prefix_len {
                            _result = (memcmp(
                                _str.offset(_str.is_null() as i32 as isize)
                                    as *const ::core::ffi::c_void,
                                _prefix.offset(_prefix.is_null() as i32 as isize)
                                    as *const ::core::ffi::c_void,
                                _prefix_len,
                            ) == 0i32) as i32 as gboolean;
                        }
                    }
                    _result
                })
            } else {
                g_str_has_prefix(
                    uri as *const gchar,
                    b"http://\0" as *const u8 as *const gchar,
                )
            }) != 0
            || (if 0 != 0 {
                ({
                    let _str: *const std::ffi::c_char = uri;
                    let _prefix: *const std::ffi::c_char =
                        b"file:///opt/kosurf/articles/\0" as *const u8 as *const std::ffi::c_char;
                    let mut _result: gboolean = FALSE;
                    if _str.is_null() || _prefix.is_null() {
                        _result = g_str_has_prefix(_str as *const gchar, _prefix as *const gchar);
                    } else {
                        let _str_len: size_t =
                            strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                        let _prefix_len: size_t =
                            strlen(_prefix.offset(_prefix.is_null() as i32 as isize)) as size_t;
                        if _str_len >= _prefix_len {
                            _result = (memcmp(
                                _str.offset(_str.is_null() as i32 as isize)
                                    as *const ::core::ffi::c_void,
                                _prefix.offset(_prefix.is_null() as i32 as isize)
                                    as *const ::core::ffi::c_void,
                                _prefix_len,
                            ) == 0i32) as i32 as gboolean;
                        }
                    }
                    _result
                })
            } else {
                g_str_has_prefix(
                    uri as *const gchar,
                    b"file:///opt/kosurf/articles/\0" as *const u8 as *const gchar,
                )
            }) != 0)) as i32;
}
static mut page_content: *mut WebKitUserContentManager =
    ::core::ptr::null::<WebKitUserContentManager>() as *mut WebKitUserContentManager;
static mut article_user_script: *mut WebKitUserScript =
    ::core::ptr::null::<WebKitUserScript>() as *mut WebKitUserScript;
static mut article_waiting: *mut GPtrArray = ::core::ptr::null::<GPtrArray>() as *mut GPtrArray;
static mut article_values: *mut JSCContext = ::core::ptr::null::<JSCContext>() as *mut JSCContext;
pub const ARTICLE_WAITING_MAX: i32 = 256i32;
unsafe extern "C" fn install_article_script() {
    if article_script.is_null() || page_content.is_null() {
        return;
    }
    let mut all_frames: gboolean = (artifact_mode != 0 || selftest != 0) as i32;
    if !article_user_script.is_null() {
        webkit_user_content_manager_remove_script(page_content, article_user_script);
        if !article_user_script.is_null() {
            webkit_user_script_unref(article_user_script);
        }
        article_user_script = ::core::ptr::null_mut::<WebKitUserScript>();
    }
    let mut js: *mut std::ffi::c_char = g_strdup_printf(
        b"%s\n;(() => {\n  const frames = %s;\n  const ok = /^https?:$/.test(location.protocol) ||\n      location.href.startsWith('file:///opt/kosurf/articles/');\n  const own = ok && (!frames || window !== top);\n  let shown = %s;\n  if (shown && own) window.kosurfArticle(true);\n  const handler = window.webkit && webkit.messageHandlers &&\n      webkit.messageHandlers.kosurfArticle;\n  if (!handler) return;\n  let latest = 0;\n  const ask = async () => {\n    const mine = ++latest;\n    for (;;) {\n      let on;\n      try { on = await handler.postMessage(shown); } catch (e) { return; }\n      if (mine !== latest) return;\n      if (on === 'again') { if (shown && own) window.kosurfArticle(true); continue; }\n      if (!!on !== shown) { shown = !!on; if (own) window.kosurfArticle(shown); }\n    }\n  };\n  ask();\n  addEventListener('pageshow', (e) => { if (e.persisted) ask(); });\n})();\0"
            as *const u8 as *const gchar,
        article_script,
        if all_frames != 0 {
            b"true\0" as *const u8 as *const std::ffi::c_char
        } else {
            b"false\0" as *const u8 as *const std::ffi::c_char
        },
        if article_on != 0 {
            b"true\0" as *const u8 as *const std::ffi::c_char
        } else {
            b"false\0" as *const u8 as *const std::ffi::c_char
        },
    ) as *mut std::ffi::c_char;
    let _drop_js = Release(js.cast(), g_free);
    article_user_script = webkit_user_script_new_for_world(
        js,
        (if all_frames != 0 {
            WEBKIT_USER_CONTENT_INJECT_ALL_FRAMES as i32
        } else {
            WEBKIT_USER_CONTENT_INJECT_TOP_FRAME as i32
        }) as WebKitUserContentInjectedFrames,
        WEBKIT_USER_SCRIPT_INJECT_AT_DOCUMENT_END,
        b"kosurf-article\0" as *const u8 as *const gchar,
        ::core::ptr::null::<*const gchar>(),
        ::core::ptr::null::<*const gchar>(),
    );
    webkit_user_content_manager_add_script(page_content, article_user_script);
}
unsafe extern "C" fn article_reply(mut reply: *mut WebKitScriptMessageReply, mut again: gboolean) {
    let mut v: *mut JSCValue = if again != 0 {
        jsc_value_new_string(
            article_values as *mut JSCContext,
            b"again\0" as *const u8 as *const std::ffi::c_char,
        )
    } else {
        jsc_value_new_boolean(article_values as *mut JSCContext, article_on as gboolean)
    };
    webkit_script_message_reply_return_value(reply, v);
    g_object_unref(v as gpointer);
}
unsafe extern "C" fn article_tell_frames(mut again: gboolean) {
    if article_waiting.is_null() {
        return;
    }
    let mut waiting: *mut GPtrArray = article_waiting;
    let _drop_waiting = Release(waiting.cast(), unref_array);
    article_waiting = g_ptr_array_new_with_free_func(::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut WebKitScriptMessageReply) -> ()>,
        GDestroyNotify,
    >(Some(
        webkit_script_message_reply_unref
            as unsafe extern "C" fn(*mut WebKitScriptMessageReply) -> (),
    )));
    let mut i: guint = 0 as guint;
    while i < (*waiting).len {
        article_reply(
            *(*waiting).pdata.offset(i as isize) as *mut WebKitScriptMessageReply,
            again,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn on_article_message(
    mut m: *mut WebKitUserContentManager,
    mut shown: *mut JSCValue,
    mut reply: *mut WebKitScriptMessageReply,
    mut d: gpointer,
) -> gboolean {
    if jsc_value_to_boolean(shown) != (article_on != 0) as i32 {
        article_reply(reply, FALSE);
        return TRUE;
    }
    if (*article_waiting).len >= ARTICLE_WAITING_MAX as guint {
        webkit_script_message_reply_return_error_message(
            *(*article_waiting).pdata.offset(0i32 as isize) as *mut WebKitScriptMessageReply,
            b"dropped\0" as *const u8 as *const std::ffi::c_char,
        );
        g_ptr_array_remove_index(article_waiting, 0 as guint);
    }
    g_ptr_array_add(
        article_waiting,
        webkit_script_message_reply_ref(reply) as gpointer,
    );
    return TRUE;
}
unsafe extern "C" fn open_article_channel(mut content: *mut WebKitUserContentManager) {
    article_values = jsc_context_new();
    article_waiting = g_ptr_array_new_with_free_func(::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut WebKitScriptMessageReply) -> ()>,
        GDestroyNotify,
    >(Some(
        webkit_script_message_reply_unref
            as unsafe extern "C" fn(*mut WebKitScriptMessageReply) -> (),
    )));
    g_signal_connect_data(
        content as gpointer,
        b"script-message-with-reply-received::kosurfArticle\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut WebKitUserContentManager,
                    *mut JSCValue,
                    *mut WebKitScriptMessageReply,
                    gpointer,
                ) -> gboolean,
            >,
            GCallback,
        >(Some(
            on_article_message
                as unsafe extern "C" fn(
                    *mut WebKitUserContentManager,
                    *mut JSCValue,
                    *mut WebKitScriptMessageReply,
                    gpointer,
                ) -> gboolean,
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
    webkit_user_content_manager_register_script_message_handler_with_reply(
        content,
        b"kosurfArticle\0" as *const u8 as *const std::ffi::c_char,
        b"kosurf-article\0" as *const u8 as *const std::ffi::c_char,
    );
}
unsafe extern "C" fn apply_article(mut on: i32) {
    if article_script.is_null()
        || article_applies(webkit_web_view_get_uri(view) as *const std::ffi::c_char) == 0
    {
        return;
    }
    install_article_script();
    article_tell_frames(FALSE);
    printf(
        b"article: %s\n\0" as *const u8 as *const std::ffi::c_char,
        if on != 0 {
            b"on\0" as *const u8 as *const std::ffi::c_char
        } else {
            b"off\0" as *const u8 as *const std::ffi::c_char
        },
    );
}
unsafe extern "C" fn ui_update() {
    if view.is_null() && native_home == 0 || controls.is_null() || ui_h == 0 {
        return;
    }
    let mut uri: *const std::ffi::c_char = if native_home != 0 {
        ::core::ptr::null::<std::ffi::c_char>()
    } else {
        webkit_web_view_get_uri(view) as *const std::ffi::c_char
    };
    let mut title: *const std::ffi::c_char = if native_home != 0 {
        b"KOSurf\0" as *const u8 as *const std::ffi::c_char
    } else if page_stopped != 0 {
        b"Page stopped. Tap Reload.\0" as *const u8 as *const std::ffi::c_char
    } else {
        webkit_web_view_get_title(view) as *const std::ffi::c_char
    };
    let mut flags: i32 = (if !view.is_null() && webkit_web_view_can_go_back(view) != 0
        || home_origin != 0 && native_home == 0
        || artifact_requested != 0
    {
        1i32
    } else {
        0i32
    }) | (if !view.is_null() && webkit_web_view_can_go_forward(view) != 0 {
        2i32
    } else {
        0i32
    }) | (if loading != 0 { 4i32 } else { 0i32 })
        | (if !article_script.is_null() && article_applies(uri) != 0 {
            (if article_on != 0 { 24i32 } else { 8i32 })
        } else {
            0i32
        })
        | (if !browser.is_null()
            && ks_place(browser, 3i32, uri, ::core::ptr::null::<std::ffi::c_char>()) != 0
        {
            (if ks_place(browser, 0i32, uri, ::core::ptr::null::<std::ffi::c_char>()) != 0 {
                96i32
            } else {
                32i32
            })
        } else {
            0i32
        })
        | (if artifact_requested != 0 {
            0i32
        } else if block_on != 0 {
            384i32
        } else {
            128i32
        });
    let mut saved: *mut uint32_t = canvas;
    canvas = uibuf;
    let mut rows: i32 = ks_toolbar(
        controls,
        uibuf,
        LW,
        LH,
        Some(
            paint_label
                as unsafe extern "C" fn(
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    *const std::ffi::c_char,
                ) -> (),
        ),
        if picker_open != 0 {
            2i32
        } else if editing != 0 {
            3i32
        } else {
            menu_open
        },
        flags,
        uri,
        title,
        orientation_mode,
    );
    canvas = saved;
    static mut drawn: i32 = 0;
    let fresh0 = drawn;
    drawn = drawn + 1;
    if fresh0 == 0 {
        printf(
            b"%lld toolbar first frame\n\0" as *const u8 as *const std::ffi::c_char,
            now_ms(),
        );
    }
    if rows < 0i32 {
        compose(235i32, 415i32);
    } else if rows != 0 {
        compose(0i32, if ui_h < rows { ui_h } else { rows });
    }
}
unsafe extern "C" fn relayout() {
    let mut old_top: i32 = page_top;
    let mut old_height: i32 = view_h;
    page_top = if fullscreen != 0 { 0i32 } else { BAR };
    view_h = LH - page_top - (if kb_visible != 0 { KB_H } else { 0i32 });
    ui_h = if menu_open != 0 {
        LH
    } else if fullscreen != 0 {
        0i32
    } else {
        BAR
    };
    if !vb.is_null() {
        wpe_view_backend_dispatch_set_size(
            vb,
            (LW / SCALE) as uint32_t,
            (view_h / SCALE) as uint32_t,
        );
    }
    if native_home != 0 && (old_top != page_top || old_height != view_h) {
        draw_home();
    }
}
unsafe extern "C" fn picker_bounds() {
    pick_x0 = LW - 622i32;
    pick_y0 = BAR;
    pick_x1 = LW - 26i32;
    pick_y1 = 516i32;
}
unsafe extern "C" fn set_menu(mut open_0: i32, mut picker: i32) {
    picker = (open_0 != 0 && picker != 0) as i32;
    if menu_open == open_0 && picker_open == picker && editing == 0 {
        return;
    }
    editing = 0i32;
    menu_open = open_0;
    picker_open = picker;
    pick_y1 = 0i32;
    pick_x1 = pick_y1;
    pick_y0 = pick_x1;
    pick_x0 = pick_y0;
    if picker != 0 {
        picker_bounds();
    }
    if open_0 != 0 {
        ks_invalidate(controls);
    }
    if open_0 != 0 {
        memset(
            uibuf.offset((BAR as size_t).wrapping_mul(LW as size_t) as isize)
                as *mut ::core::ffi::c_void,
            0i32,
            ((LH - BAR) as size_t)
                .wrapping_mul(LW as size_t)
                .wrapping_mul(4 as size_t),
        );
    }
    relayout();
    ui_update();
    if open_0 == 0 {
        compose(0i32, LH);
        if kb_visible != 0 {
            draw_keyboard();
        }
        if ek.clean.is_some() {
            ek.clean.expect("non-null function pointer")(0i32);
        }
    }
}
unsafe extern "C" fn set_fullscreen(mut on: i32) {
    if on != 0 && kb_visible != 0 {
        show_keyboard(0i32);
    }
    if fullscreen == on {
        return;
    }
    ks_invalidate(controls);
    fullscreen = on;
    picker_open = 0i32;
    menu_open = picker_open;
    relayout();
    ui_update();
    compose(0i32, LH);
}
unsafe extern "C" fn set_rotation(mut r: i32) {
    if r == rotation {
        return;
    }
    rotation = r;
    if kb_visible != 0 {
        kb_visible = 0i32;
        cancel_focus();
    }
    alloc_canvas();
    view_h = 0i32;
    relayout();
    if picker_open != 0 {
        picker_bounds();
    }
    fill(0i32, 0i32, LW, LH, 255i32);
    present(0i32, 0i32, LW, LH);
    if ek.clean.is_some() {
        ek.clean.expect("non-null function pointer")(1i32);
    }
    ui_update();
    if native_home != 0 {
        compose(0i32, LH);
    }
    printf(
        b"rotation %d\n\0" as *const u8 as *const std::ffi::c_char,
        rotation,
    );
}
unsafe extern "C" fn choose_rotation() -> i32 {
    let mut land: i32 = (rotation == 90i32 || rotation == 270i32) as i32;
    let mut sland: i32 = (sensed == 90i32 || sensed == 270i32) as i32;
    if strcmp(
        orientation_mode,
        b"portrait\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        return if sensed >= 0i32 && sland == 0 {
            sensed
        } else if land != 0 {
            0i32
        } else {
            rotation
        };
    }
    if strcmp(
        orientation_mode,
        b"landscape\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        return if sensed >= 0i32 && sland != 0 {
            sensed
        } else if land != 0 {
            rotation
        } else {
            90i32
        };
    }
    return if sensed >= 0i32 { sensed } else { rotation };
}
unsafe extern "C" fn sensor_settled(mut d: gpointer) -> gboolean {
    settle_timer = 0 as guint;
    sensed = pending_sensed;
    set_rotation(choose_rotation());
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn sensor_reported(mut raw: i32) {
    if asleep != 0 {
        return;
    }
    let mut r: i32 = if raw == 0x18 as i32 {
        0i32
    } else if raw == 0x19 as i32 {
        270i32
    } else if raw == 0x17 as i32 {
        180i32
    } else if raw == 0x1a as i32 {
        90i32
    } else {
        -(1i32)
    };
    if r < 0i32 {
        return;
    }
    pending_sensed = r;
    if settle_timer != 0 {
        g_source_remove(settle_timer);
    }
    settle_timer = g_timeout_add(
        400 as guint,
        Some(sensor_settled as unsafe extern "C" fn(gpointer) -> gboolean),
        NULL_0,
    );
}
unsafe extern "C" fn orientation_named(
    mut name: *const std::ffi::c_char,
) -> *const std::ffi::c_char {
    static mut modes: [*const std::ffi::c_char; 3] = [
        b"auto\0" as *const u8 as *const std::ffi::c_char,
        b"portrait\0" as *const u8 as *const std::ffi::c_char,
        b"landscape\0" as *const u8 as *const std::ffi::c_char,
    ];
    let mut i: size_t = 0 as size_t;
    while !name.is_null()
        && i < (::core::mem::size_of::<[*const std::ffi::c_char; 3]>() as usize)
            .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as usize)
    {
        if strcmp(name, modes[i as usize]) == 0 {
            return modes[i as usize];
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<std::ffi::c_char>();
}
unsafe extern "C" fn home_label(
    mut x: i32,
    mut y: i32,
    mut width: i32,
    mut size: i32,
    mut heavy: i32,
    mut gray: i32,
    mut label: *const std::ffi::c_char,
) {
    text(
        if heavy != 0 { bold } else { face },
        size,
        x,
        y,
        label,
        gray,
        255i32,
        x + width,
    );
}
unsafe extern "C" fn draw_home() {
    let mut saved_canvas: *mut uint32_t = canvas;
    canvas = pagebuf;
    ks_draw(
        browser,
        pagebuf,
        LW,
        view_h,
        Some(
            home_label
                as unsafe extern "C" fn(
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    i32,
                    *const std::ffi::c_char,
                ) -> (),
        ),
    );
    canvas = saved_canvas;
}
unsafe extern "C" fn show_home() {
    if browser.is_null() {
        return;
    }
    cancel_focus();
    if kb_visible != 0 {
        show_keyboard(0i32);
    }
    native_home = 1i32;
    ks_reset(browser);
    draw_home();
    compose(0i32, LH);
}
unsafe extern "C" fn home_event(mut x: i32, mut y: i32, mut turn: i32) {
    match ks_event(browser, x, y, turn) {
        1 => {
            let mut dest: *const std::ffi::c_char = ks_destination(browser);
            if !dest.is_null() {
                navigate(dest);
            }
            return;
        }
        2 => {
            if fullscreen != 0 {
                set_fullscreen(0i32);
            }
            native_edit();
            return;
        }
        _ => {
            draw_home();
            compose(page_top, LH);
        }
    };
}
unsafe extern "C" fn remember_visit(mut unused: gpointer) -> gboolean {
    visit_timer = 0 as guint;
    if native_home == 0 && committed != 0 && loading == 0 && switching == 0 && page_stopped == 0 {
        ks_place(
            browser,
            1i32,
            webkit_web_view_get_uri(view) as *const std::ffi::c_char,
            webkit_web_view_get_title(view) as *const std::ffi::c_char,
        );
    }
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn schedule_visit() {
    if visit_timer != 0 {
        g_source_remove(visit_timer);
    }
    visit_timer = 0 as guint;
    if !browser.is_null() && native_home == 0 && committed != 0 && loading == 0 && switching == 0 {
        visit_timer = g_timeout_add(
            600 as guint,
            Some(remember_visit as unsafe extern "C" fn(gpointer) -> gboolean),
            NULL_0,
        );
    }
}
unsafe extern "C" fn ui_command(
    mut command: *const std::ffi::c_char,
    mut argument: *const std::ffi::c_char,
) {
    if !view.is_null()
        && native_home == 0
        && !browser.is_null()
        && strcmp(
            command,
            b"bookmark\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
    {
        let mut ok: i32 = ks_place(
            browser,
            2i32,
            webkit_web_view_get_uri(view) as *const std::ffi::c_char,
            webkit_web_view_get_title(view) as *const std::ffi::c_char,
        );
        if ok == 0 {
            ks_error(controls);
        }
        ui_update();
        return;
    }
    if strcmp(command, b"menu\0" as *const u8 as *const std::ffi::c_char) == 0 {
        set_menu(
            (strcmp(argument, b"close\0" as *const u8 as *const std::ffi::c_char) != 0i32) as i32,
            (strcmp(
                argument,
                b"orientation\0" as *const u8 as *const std::ffi::c_char,
            ) == 0) as i32,
        );
        return;
    }
    set_menu(0i32, 0i32);
    if strcmp(command, b"back\0" as *const u8 as *const std::ffi::c_char) == 0 {
        go_back();
    } else if strcmp(
        command,
        b"forward\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        go_forward();
    } else if strcmp(command, b"reload\0" as *const u8 as *const std::ffi::c_char) == 0 {
        if !retry_uri.is_null() {
            if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
                g_free_sized(
                    retry_uri as gpointer,
                    (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
                );
            } else {
                g_free(retry_uri as gpointer);
            };
        }
        retry_uri = ::core::ptr::null_mut::<std::ffi::c_char>();
        page_stopped = 0i32;
        if native_home != 0 {
            show_home();
        } else {
            webkit_web_view_reload(view);
        }
    } else if strcmp(command, b"stop\0" as *const u8 as *const std::ffi::c_char) == 0 {
        if !view.is_null() {
            webkit_web_view_stop_loading(view);
        }
    } else if strcmp(command, b"go\0" as *const u8 as *const std::ffi::c_char) == 0 {
        if *argument != 0 {
            go_to(argument);
        }
    } else if strcmp(
        command,
        b"library\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        if native_home != 0 {
            show_home();
        } else if switch_browser(start_page) == 0 {
            webkit_web_view_load_uri(view, start_page as *const gchar);
        }
    } else if strcmp(
        command,
        b"fullscreen\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        set_fullscreen(1i32);
    } else if strcmp(
        command,
        b"orientation\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        let mut mode: *const std::ffi::c_char = orientation_named(argument);
        if !mode.is_null() {
            orientation_mode = mode;
            save_setting(
                b"orientation\0" as *const u8 as *const std::ffi::c_char,
                mode,
            );
            set_rotation(choose_rotation());
        }
    } else if !view.is_null()
        && strcmp(
            command,
            b"article\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
    {
        article_on =
            (strcmp(argument, b"on\0" as *const u8 as *const std::ffi::c_char) == 0) as i32;
        save_setting(
            b"article\0" as *const u8 as *const std::ffi::c_char,
            if article_on != 0 {
                b"on\0" as *const u8 as *const std::ffi::c_char
            } else {
                b"off\0" as *const u8 as *const std::ffi::c_char
            },
        );
        apply_article(article_on);
    } else if strcmp(
        command,
        b"blocking\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
    {
        toggle_blocking();
    } else if strcmp(command, b"clean\0" as *const u8 as *const std::ffi::c_char) == 0 {
        if ek.clean.is_some() {
            ek.clean.expect("non-null function pointer")(1i32);
        }
    } else if strcmp(command, b"exit\0" as *const u8 as *const std::ffi::c_char) == 0 {
        g_main_loop_quit(loop_0);
    }
    ui_update();
}
unsafe extern "C" fn native_edit() {
    menu_open = 1i32;
    picker_open = 0i32;
    editing = 1i32;
    relayout();
    ui_update();
}
unsafe extern "C" fn native_tap(mut x: i32, mut y: i32) {
    static mut commands: [*const std::ffi::c_char; 20] = [
        ::core::ptr::null::<std::ffi::c_char>(),
        b"back\0" as *const u8 as *const std::ffi::c_char,
        b"forward\0" as *const u8 as *const std::ffi::c_char,
        b"reload\0" as *const u8 as *const std::ffi::c_char,
        b"stop\0" as *const u8 as *const std::ffi::c_char,
        ::core::ptr::null::<std::ffi::c_char>(),
        b"article\0" as *const u8 as *const std::ffi::c_char,
        b"fullscreen\0" as *const u8 as *const std::ffi::c_char,
        b"library\0" as *const u8 as *const std::ffi::c_char,
        b"menu\0" as *const u8 as *const std::ffi::c_char,
        b"menu\0" as *const u8 as *const std::ffi::c_char,
        b"menu\0" as *const u8 as *const std::ffi::c_char,
        b"orientation\0" as *const u8 as *const std::ffi::c_char,
        b"orientation\0" as *const u8 as *const std::ffi::c_char,
        b"orientation\0" as *const u8 as *const std::ffi::c_char,
        b"bookmark\0" as *const u8 as *const std::ffi::c_char,
        b"clean\0" as *const u8 as *const std::ffi::c_char,
        b"exit\0" as *const u8 as *const std::ffi::c_char,
        b"go\0" as *const u8 as *const std::ffi::c_char,
        b"blocking\0" as *const u8 as *const std::ffi::c_char,
    ];
    let mut action: i32 = ks_tap(controls, LW, LH, x, y);
    if action == 5i32 {
        native_edit();
        return;
    }
    if action <= 0i32
        || action as size_t
            >= (::core::mem::size_of::<[*const std::ffi::c_char; 20]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as usize)
    {
        ui_update();
        return;
    }
    let mut arg: *const std::ffi::c_char = b"\0" as *const u8 as *const std::ffi::c_char;
    match action {
        6 => {
            arg = if article_on != 0 {
                b"off\0" as *const u8 as *const std::ffi::c_char
            } else {
                b"on\0" as *const u8 as *const std::ffi::c_char
            };
        }
        9 => {
            arg = b"orientation\0" as *const u8 as *const std::ffi::c_char;
        }
        10 => {
            arg = b"open\0" as *const u8 as *const std::ffi::c_char;
        }
        11 => {
            arg = b"close\0" as *const u8 as *const std::ffi::c_char;
        }
        12 => {
            arg = b"auto\0" as *const u8 as *const std::ffi::c_char;
        }
        13 => {
            arg = b"portrait\0" as *const u8 as *const std::ffi::c_char;
        }
        14 => {
            arg = b"landscape\0" as *const u8 as *const std::ffi::c_char;
        }
        18 => {
            let mut dest: *mut std::ffi::c_char = g_strdup_inline(ks_address(controls));
            let _drop_dest = Release(dest.cast(), g_free);
            if !dest.is_null()
                && g_uri_is_valid(
                    dest,
                    G_URI_FLAGS_PARSE_RELAXED,
                    ::core::ptr::null_mut::<*mut GError>(),
                ) != 0
            {
                ui_command(b"go\0" as *const u8 as *const std::ffi::c_char, dest);
            }
            return;
        }
        _ => {}
    }
    ui_command(commands[action as usize], arg);
}
unsafe extern "C" fn on_load(mut v: *mut WebKitWebView, mut ev: WebKitLoadEvent, mut d: gpointer) {
    let mut uri: *const std::ffi::c_char = webkit_web_view_get_uri(v) as *const std::ffi::c_char;
    if switching != 0 {
        return;
    }
    if switch_browser(uri) != 0 {
        return;
    }
    if ev as u32 == WEBKIT_LOAD_STARTED as i32 as u32 {
        committed = 0i32;
    }
    if ev as u32 == WEBKIT_LOAD_COMMITTED as i32 as u32 {
        committed = 1i32;
        if g_strcmp0(uri, start_page) == 0 {
            if native_home == 0 {
                show_home();
            }
        } else {
            native_home = 0i32;
        }
        if artifact_mode != 0 && is_artifact_url(uri) == 0 {
            webkit_web_view_stop_loading(v);
            return;
        }
        if artifact_requested == 0 {
            remember_library(uri);
        }
        if artifact_mode != 0
            && artifact_committed == 0
            && !retry_uri.is_null()
            && g_strcmp0(retry_uri, uri) == 0
        {
            retry_timer = g_timeout_add(
                2000 as guint,
                Some(check_artifact_error as unsafe extern "C" fn(gpointer) -> gboolean),
                NULL_0,
            );
        }
        if artifact_mode != 0 {
            artifact_committed = TRUE as gboolean;
        }
    }
    if ev as u32 == WEBKIT_LOAD_STARTED as i32 as u32 {
        cancel_focus();
        page_stopped = 0i32;
    }
    loading = (ev as u32 != WEBKIT_LOAD_FINISHED as i32 as u32) as i32;
    schedule_visit();
    if ev as u32 == WEBKIT_LOAD_STARTED as i32 as u32
        || ev as u32 == WEBKIT_LOAD_FINISHED as i32 as u32
    {
        printf(
            b"%lld load %s\n\0" as *const u8 as *const std::ffi::c_char,
            now_ms(),
            if loading != 0 {
                b"started\0" as *const u8 as *const std::ffi::c_char
            } else {
                b"finished\0" as *const u8 as *const std::ffi::c_char
            },
        );
    }
    if ev as u32 == WEBKIT_LOAD_FINISHED as i32 as u32
        && article_on != 0
        && !article_script.is_null()
        && article_applies(webkit_web_view_get_uri(view) as *const std::ffi::c_char) != 0
    {
        article_tell_frames(TRUE);
    }
    ui_update();
}
unsafe extern "C" fn on_load_failed(
    mut v: *mut WebKitWebView,
    mut event: WebKitLoadEvent,
    mut uri: *const std::ffi::c_char,
    mut error: *mut GError,
    mut data: gpointer,
) -> gboolean {
    committed = 0i32;
    return switch_browser(uri);
}
unsafe extern "C" fn on_create(
    mut v: *mut WebKitWebView,
    mut a: *mut WebKitNavigationAction,
    mut d: gpointer,
) -> *mut WebKitWebView {
    let mut request: *mut WebKitURIRequest = webkit_navigation_action_get_request(a);
    let mut uri: *const std::ffi::c_char =
        webkit_uri_request_get_uri(request) as *const std::ffi::c_char;
    if switch_browser(uri) == 0 && (artifact_mode == 0 || is_artifact_url(uri) != 0) {
        webkit_web_view_load_request(v, request);
    }
    return ::core::ptr::null_mut::<WebKitWebView>();
}
unsafe extern "C" fn on_crash(
    mut v: *mut WebKitWebView,
    mut r: WebKitWebProcessTerminationReason,
    mut d: gpointer,
) {
    if r as u32 == WEBKIT_WEB_PROCESS_TERMINATED_BY_API as i32 as u32 {
        return;
    }
    printf(
        b"%lld web process ended (%s), waiting for manual reload\n\0" as *const u8
            as *const std::ffi::c_char,
        now_ms(),
        if r as u32 == WEBKIT_WEB_PROCESS_EXCEEDED_MEMORY_LIMIT as i32 as u32 {
            b"memory\0" as *const u8 as *const std::ffi::c_char
        } else {
            b"crash\0" as *const u8 as *const std::ffi::c_char
        },
    );
    cancel_focus();
    page_stopped = 1i32;
    loading = 0i32;
    if selftest != 0 {
        g_main_loop_quit(loop_0);
    } else {
        ui_update();
    };
}
unsafe extern "C" fn on_uri(mut o: *mut GObject, mut p: *mut GParamSpec, mut d: gpointer) {
    let mut uri: *const std::ffi::c_char =
        webkit_web_view_get_uri(o as *mut ::core::ffi::c_void as *mut WebKitWebView)
            as *const std::ffi::c_char;
    if switch_browser(uri) != 0 {
        return;
    }
    schedule_visit();
    if artifact_requested == 0 {
        remember_library(uri);
    }
    if !retry_uri.is_null() && g_strcmp0(retry_uri, uri) != 0 {
        if !retry_uri.is_null() {
            if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
                g_free_sized(
                    retry_uri as gpointer,
                    (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
                );
            } else {
                g_free(retry_uri as gpointer);
            };
        }
        retry_uri = ::core::ptr::null_mut::<std::ffi::c_char>();
    }
    ui_update();
}
unsafe extern "C" fn on_title(mut o: *mut GObject, mut p: *mut GParamSpec, mut d: gpointer) {
    schedule_visit();
    ui_update();
}
unsafe extern "C" fn on_signal(mut d: gpointer) -> gboolean {
    g_main_loop_quit(loop_0);
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn on_sleep(mut d: gpointer) -> gboolean {
    if asleep != 0 || canvas.is_null() {
        return G_SOURCE_CONTINUE;
    }
    asleep = 1i32;
    if ek.interaction.is_some() {
        ek.interaction.expect("non-null function pointer")(0i32, now_ms());
    }
    schedule_refresh();
    target = T_NONE as i32;
    fill(0i32, 0i32, LW, LH, 255i32);
    let mut cy: i32 = LH / 2i32;
    text_centered(
        bold,
        56i32,
        0i32,
        cy - 70i32,
        LW,
        80i32,
        b"Sleeping\0" as *const u8 as *const std::ffi::c_char,
        0i32,
        255i32,
    );
    text_centered(
        face,
        30i32,
        0i32,
        cy + 10i32,
        LW,
        50i32,
        b"Press the power button to wake\0" as *const u8 as *const std::ffi::c_char,
        0x55 as i32,
        255i32,
    );
    text_centered(
        bold,
        26i32,
        0i32,
        LH - 120i32,
        LW,
        50i32,
        b"KOSurf\0" as *const u8 as *const std::ffi::c_char,
        0x88 as i32,
        255i32,
    );
    present(0i32, 0i32, LW, LH);
    if ek.clean.is_some() {
        ek.clean.expect("non-null function pointer")(1i32);
    }
    printf(b"asleep\n\0" as *const u8 as *const std::ffi::c_char);
    fflush(stdout);
    return G_SOURCE_CONTINUE;
}
unsafe extern "C" fn on_wake(mut d: gpointer) -> gboolean {
    if asleep == 0 {
        return G_SOURCE_CONTINUE;
    }
    asleep = 0i32;
    compose(0i32, LH);
    if kb_visible != 0 && menu_open == 0 {
        draw_keyboard();
    }
    if ek.clean.is_some() {
        ek.clean.expect("non-null function pointer")(1i32);
    }
    schedule_refresh();
    printf(b"awake\n\0" as *const u8 as *const std::ffi::c_char);
    fflush(stdout);
    return G_SOURCE_CONTINUE;
}
static mut artifact_rules: [std::ffi::c_char; 972] = unsafe {
    ::core::mem::transmute::<
        [u8; 972],
        [std::ffi::c_char; 972],
    >(
        *b"[{\"trigger\":{\"url-filter\":\".*\"},\"action\":{\"type\":\"block\"}},{\"trigger\":{\"url-filter\":\"^https://claude\\\\.ai(:443)?/\",\"top-url-filter-is-case-sensitive\":true,\"if-top-url\":[\"^https://claude\\\\.ai(:443)?/artifact/[^?#]\"]},\"action\":{\"type\":\"ignore-previous-rules\"}},{\"trigger\":{\"url-filter\":\"^https://claudeusercontent\\\\.com(:443)?/\",\"top-url-filter-is-case-sensitive\":true,\"if-top-url\":[\"^https://claude\\\\.ai(:443)?/artifact/[^?#]\"]},\"action\":{\"type\":\"ignore-previous-rules\"}},{\"trigger\":{\"url-filter\":\"^https://[a-z0-9.-]+\\\\.claudeusercontent\\\\.com(:443)?/\",\"top-url-filter-is-case-sensitive\":true,\"if-top-url\":[\"^https://claude\\\\.ai(:443)?/artifact/[^?#]\"]},\"action\":{\"type\":\"ignore-previous-rules\"}},{\"trigger\":{\"url-filter\":\".*\",\"resource-type\":[\"top-document\"]},\"action\":{\"type\":\"block\"}},{\"trigger\":{\"url-filter\":\"^https://claude\\\\.ai(:443)?/artifact/[^?#]\",\"url-filter-is-case-sensitive\":true,\"resource-type\":[\"top-document\"]},\"action\":{\"type\":\"ignore-previous-rules\"}}]\0",
    )
};
unsafe extern "C" fn artifact_filter_saved(
    mut source: *mut GObject,
    mut result: *mut GAsyncResult,
    mut data: gpointer,
) {
    let mut load: *mut ArtifactFilterLoad = data as *mut ArtifactFilterLoad;
    (*load).filter = webkit_user_content_filter_store_save_finish(
        source as *mut ::core::ffi::c_void as *mut WebKitUserContentFilterStore,
        result,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    g_main_loop_quit((*load).loop_0);
}
unsafe extern "C" fn install_artifact_filter(
    mut manager: *mut WebKitUserContentManager,
    mut settings: *mut WebKitSettings,
) -> gboolean {
    let mut features: *mut WebKitFeatureList = webkit_settings_get_all_features();
    let mut service_workers_disabled: gboolean = FALSE;
    let mut i: gsize = 0 as gsize;
    while i < webkit_feature_list_get_length(features as *mut WebKitFeatureList) {
        let mut feature: *mut WebKitFeature =
            webkit_feature_list_get(features as *mut WebKitFeatureList, i) as *mut WebKitFeature;
        let mut id: *const std::ffi::c_char =
            webkit_feature_get_identifier(feature as *mut WebKitFeature);
        if strcmp(
            id,
            b"ServiceWorkers\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
            || strcmp(
                id,
                b"SharedWorker\0" as *const u8 as *const std::ffi::c_char,
            ) == 0
        {
            webkit_settings_set_feature_enabled(settings, feature, FALSE);
            if strcmp(
                id,
                b"ServiceWorkers\0" as *const u8 as *const std::ffi::c_char,
            ) == 0
            {
                service_workers_disabled = (webkit_settings_get_feature_enabled(settings, feature)
                    == 0) as i32 as gboolean;
            }
        }
        i = i.wrapping_add(1);
    }
    webkit_feature_list_unref(features as *mut WebKitFeatureList);
    if service_workers_disabled == 0 {
        return FALSE;
    }
    let mut path: *mut std::ffi::c_char = g_build_filename(
        home as *const gchar,
        b"cache\0" as *const u8 as *const std::ffi::c_char,
        b"content-filters\0" as *const u8 as *const std::ffi::c_char,
        NULL_0,
    ) as *mut std::ffi::c_char;
    let _drop_path = Release(path.cast(), g_free);
    if g_mkdir_with_parents(path, 0o700 as gint) < 0i32 {
        return FALSE;
    }
    let mut store: *mut WebKitUserContentFilterStore = webkit_user_content_filter_store_new(path);
    let _drop_store = Release(store.cast(), g_object_unref);
    let mut bytes: *mut GBytes = g_bytes_new_static(
        &raw const artifact_rules as *const std::ffi::c_char as gconstpointer,
        (::core::mem::size_of::<[std::ffi::c_char; 972]>() as gsize).wrapping_sub(1 as gsize),
    );
    let _drop_bytes = Release(bytes.cast(), unref_bytes);
    let mut load: ArtifactFilterLoad = ArtifactFilterLoad {
        loop_0: g_main_loop_new(::core::ptr::null_mut::<GMainContext>(), FALSE),
        filter: ::core::ptr::null_mut::<WebKitUserContentFilter>(),
    };
    webkit_user_content_filter_store_save(
        store,
        b"artifact-compat\0" as *const u8 as *const gchar,
        bytes,
        ::core::ptr::null_mut::<GCancellable>(),
        Some(
            artifact_filter_saved
                as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> (),
        ),
        &raw mut load as gpointer,
    );
    g_main_loop_run(load.loop_0);
    g_main_loop_unref(load.loop_0);
    if load.filter.is_null() {
        return FALSE;
    }
    webkit_user_content_manager_add_filter(manager, load.filter);
    webkit_user_content_filter_unref(load.filter as *mut WebKitUserContentFilter);
    return TRUE;
}
// Ads and trackers: the rules come from blocks.rs. WebKit compiles them once and
// keeps the result in the profile's cache folder.
static mut block_on: i32 = 1;
static mut block_filter: *mut WebKitUserContentFilter = ::core::ptr::null_mut();
static mut block_pending: i32 = 0;
// What waits for the rules, so that no request gets ahead of them.
static mut block_holds_start: i32 = 0;
static mut block_holds_reload: i32 = 0;
unsafe extern "C" fn block_ready(filter: *mut WebKitUserContentFilter) {
    block_pending = 0;
    if filter.is_null() {
        // Show it as off for this session. The saved choice stays.
        eprintln!("blocking: rules unavailable");
        block_on = 0;
        if !controls.is_null() {
            ui_update();
        }
    } else {
        block_filter = filter;
        if block_on != 0 {
            webkit_user_content_manager_add_filter(page_content, filter);
            println!("{} blocking ready", now_ms());
        }
    }
    let start = block_holds_start != 0;
    let reload = block_holds_reload != 0;
    block_holds_start = 0;
    block_holds_reload = 0;
    if start {
        start_browsing();
    } else if reload && !view.is_null() && native_home == 0 && switching == 0 {
        webkit_web_view_reload(view);
    }
}
unsafe extern "C" fn block_saved(
    source: *mut GObject,
    result: *mut GAsyncResult,
    _data: gpointer,
) {
    block_ready(webkit_user_content_filter_store_save_finish(
        source.cast(),
        result,
        ::core::ptr::null_mut(),
    ));
}
unsafe extern "C" fn block_loaded(
    source: *mut GObject,
    result: *mut GAsyncResult,
    _data: gpointer,
) {
    let store: *mut WebKitUserContentFilterStore = source.cast();
    let filter =
        webkit_user_content_filter_store_load_finish(store, result, ::core::ptr::null_mut());
    if !filter.is_null() {
        block_ready(filter);
        return;
    }
    let rules = kosurf_block_rules();
    let bytes = g_bytes_new_static(rules.cast(), strlen(rules) as gsize);
    let _drop_bytes = Release(bytes.cast(), unref_bytes);
    webkit_user_content_filter_store_save(
        store,
        kosurf_block_rules_id() as *const gchar,
        bytes,
        ::core::ptr::null_mut(),
        Some(block_saved as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> ()),
        NULL_0,
    );
}
unsafe extern "C" fn start_blocking() {
    // Artifact mode has a stricter list of its own.
    if block_on == 0 || artifact_mode != 0 || page_content.is_null() || block_pending != 0 {
        return;
    }
    if !block_filter.is_null() {
        webkit_user_content_manager_add_filter(page_content, block_filter);
        return;
    }
    let path = g_build_filename(
        home as *const gchar,
        b"cache\0" as *const u8 as *const std::ffi::c_char,
        b"content-filters\0" as *const u8 as *const std::ffi::c_char,
        NULL_0,
    ) as *mut std::ffi::c_char;
    let _drop_path = Release(path.cast(), g_free);
    if g_mkdir_with_parents(path, 0o700 as gint) < 0i32 {
        block_ready(::core::ptr::null_mut());
        return;
    }
    let store = webkit_user_content_filter_store_new(path);
    let _drop_store = Release(store.cast(), g_object_unref);
    block_pending = 1;
    webkit_user_content_filter_store_load(
        store,
        kosurf_block_rules_id() as *const gchar,
        ::core::ptr::null_mut(),
        Some(block_loaded as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> ()),
        NULL_0,
    );
}
unsafe extern "C" fn toggle_blocking() {
    block_on = (block_on == 0) as i32;
    save_setting(
        b"blocking\0" as *const u8 as *const std::ffi::c_char,
        if block_on != 0 {
            b"on\0" as *const u8 as *const std::ffi::c_char
        } else {
            b"off\0" as *const u8 as *const std::ffi::c_char
        },
    );
    if block_on != 0 {
        start_blocking();
    } else if !block_filter.is_null() && !page_content.is_null() {
        webkit_user_content_manager_remove_filter(page_content, block_filter);
    }
    println!("blocking: {}", if block_on != 0 { "on" } else { "off" });
    block_holds_reload = (block_on != 0 && block_pending != 0) as i32;
    if block_holds_reload == 0 && !view.is_null() && native_home == 0 {
        webkit_web_view_reload(view);
    }
}
unsafe extern "C" fn artifact_resource_category(
    mut uri: *const std::ffi::c_char,
) -> *const std::ffi::c_char {
    let mut parsed: *mut GUri = artifact_parse_https(uri);
    let _drop_parsed = Release(parsed.cast(), unref_uri);
    if parsed.is_null() {
        return b"other\0" as *const u8 as *const std::ffi::c_char;
    }
    let mut host: *const std::ffi::c_char = g_uri_get_host(parsed) as *const std::ffi::c_char;
    if g_ascii_strcasecmp(
        host as *const gchar,
        b"claude.ai\0" as *const u8 as *const gchar,
    ) == 0
    {
        return b"claude.ai\0" as *const u8 as *const std::ffi::c_char;
    }
    let mut lower: *mut std::ffi::c_char =
        g_ascii_strdown(host as *const gchar, -(1 as gssize)) as *mut std::ffi::c_char;
    let _drop_lower = Release(lower.cast(), g_free);
    if strcmp(
        lower,
        b"claudeusercontent.com\0" as *const u8 as *const std::ffi::c_char,
    ) == 0
        || (if 0 != 0 {
            ({
                let _str: *const std::ffi::c_char = lower;
                let _suffix: *const std::ffi::c_char =
                    b".claudeusercontent.com\0" as *const u8 as *const std::ffi::c_char;
                let mut _result: gboolean = FALSE;
                if _str.is_null() || _suffix.is_null() {
                    _result = g_str_has_suffix(_str as *const gchar, _suffix as *const gchar);
                } else {
                    let _str_len: size_t =
                        strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                    let _suffix_len: size_t =
                        strlen(_suffix.offset(_suffix.is_null() as i32 as isize)) as size_t;
                    if _str_len >= _suffix_len {
                        _result = (memcmp(
                            _str.offset(_str_len as isize)
                                .offset(-(_suffix_len as isize))
                                as *const ::core::ffi::c_void,
                            _suffix.offset(_suffix.is_null() as i32 as isize)
                                as *const ::core::ffi::c_void,
                            _suffix_len,
                        ) == 0i32) as i32 as gboolean;
                    }
                }
                _result
            })
        } else {
            g_str_has_suffix(
                lower,
                b".claudeusercontent.com\0" as *const u8 as *const gchar,
            )
        }) != 0
    {
        return b"claudeusercontent.com\0" as *const u8 as *const std::ffi::c_char;
    }
    return b"other\0" as *const u8 as *const std::ffi::c_char;
}
unsafe extern "C" fn artifact_resource_failed(
    mut resource: *mut WebKitWebResource,
    mut error: *mut GError,
    mut data: gpointer,
) {
    printf(
        b"artifact resource %s failed (%d)\n\0" as *const u8 as *const std::ffi::c_char,
        artifact_resource_category(webkit_web_resource_get_uri(resource) as *const std::ffi::c_char),
        (*error).code,
    );
}
unsafe extern "C" fn artifact_resource_finished(
    mut resource: *mut WebKitWebResource,
    mut data: gpointer,
) {
    let mut response: *mut WebKitURIResponse = webkit_web_resource_get_response(resource);
    if response.is_null() {
        return;
    }
    let mut status: guint = webkit_uri_response_get_status_code(response);
    if status >= 400 as guint {
        printf(
            b"artifact resource %s HTTP %u\n\0" as *const u8 as *const std::ffi::c_char,
            artifact_resource_category(
                webkit_web_resource_get_uri(resource) as *const std::ffi::c_char
            ),
            status,
        );
    }
}
unsafe extern "C" fn artifact_resource_started(
    mut v: *mut WebKitWebView,
    mut resource: *mut WebKitWebResource,
    mut request: *mut WebKitURIRequest,
    mut data: gpointer,
) {
    g_signal_connect_data(
        resource as gpointer,
        b"failed\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut WebKitWebResource, *mut GError, gpointer) -> ()>,
            GCallback,
        >(Some(
            artifact_resource_failed
                as unsafe extern "C" fn(*mut WebKitWebResource, *mut GError, gpointer) -> (),
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
    g_signal_connect_data(
        resource as gpointer,
        b"finished\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut WebKitWebResource, gpointer) -> ()>,
            GCallback,
        >(Some(
            artifact_resource_finished
                as unsafe extern "C" fn(*mut WebKitWebResource, gpointer) -> (),
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
}
unsafe extern "C" fn open_session() -> *mut WebKitNetworkSession {
    let mut data: [std::ffi::c_char; 512] = [0; 512];
    let mut cache: [std::ffi::c_char; 512] = [0; 512];
    let mut cookies: [std::ffi::c_char; 560] = [0; 560];
    snprintf(
        &raw mut data as *mut std::ffi::c_char,
        ::core::mem::size_of::<[std::ffi::c_char; 512]>() as size_t,
        b"%s/data\0" as *const u8 as *const std::ffi::c_char,
        home,
    );
    snprintf(
        &raw mut cache as *mut std::ffi::c_char,
        ::core::mem::size_of::<[std::ffi::c_char; 512]>() as size_t,
        b"%s/cache\0" as *const u8 as *const std::ffi::c_char,
        home,
    );
    snprintf(
        &raw mut cookies as *mut std::ffi::c_char,
        ::core::mem::size_of::<[std::ffi::c_char; 560]>() as size_t,
        b"%s/cookies.sqlite\0" as *const u8 as *const std::ffi::c_char,
        &raw mut data as *mut std::ffi::c_char,
    );
    g_mkdir_with_parents(&raw mut data as *mut std::ffi::c_char, 0o700 as gint);
    g_mkdir_with_parents(&raw mut cache as *mut std::ffi::c_char, 0o700 as gint);
    let mut s: *mut WebKitNetworkSession = webkit_network_session_new(
        &raw mut data as *mut std::ffi::c_char,
        &raw mut cache as *mut std::ffi::c_char,
    );
    webkit_cookie_manager_set_persistent_storage(
        webkit_network_session_get_cookie_manager(s),
        &raw mut cookies as *mut std::ffi::c_char,
        WEBKIT_COOKIE_PERSISTENT_STORAGE_SQLITE,
    );
    return s;
}
unsafe extern "C" fn open_context() -> *mut WebKitWebContext {
    let mut net: *mut WebKitMemoryPressureSettings = webkit_memory_pressure_settings_new();
    webkit_memory_pressure_settings_set_memory_limit(net, 128 as guint);
    webkit_network_session_set_memory_pressure_settings(net);
    webkit_memory_pressure_settings_free(net);
    let mut web: *mut WebKitMemoryPressureSettings = webkit_memory_pressure_settings_new();
    webkit_memory_pressure_settings_set_memory_limit(web, kosurf_page_limit_mib() as guint);
    webkit_memory_pressure_settings_set_strict_threshold(web, 0.85f64);
    webkit_memory_pressure_settings_set_conservative_threshold(web, 0.65f64);
    let mut c: *mut WebKitWebContext = g_object_new(
        webkit_web_context_get_type(),
        b"memory-pressure-settings\0" as *const u8 as *const gchar,
        web,
        NULL_0,
    ) as *mut WebKitWebContext;
    webkit_memory_pressure_settings_free(web);
    webkit_web_context_set_cache_model(c, WEBKIT_CACHE_MODEL_DOCUMENT_BROWSER);
    return c;
}
static mut st_step: i32 = 0;
static mut st_passed: i32 = 0;
static mut st_wait: i32 = 0;
unsafe extern "C" fn st_tap_at(mut x: i32, mut y: i32) {
    touch_down(x, y);
    touch_up(x, y);
}
unsafe extern "C" fn st_report(mut o: *mut GObject, mut r: *mut GAsyncResult, mut d: gpointer) {
    let mut v: *mut JSCValue = webkit_web_view_evaluate_javascript_finish(
        o as *mut ::core::ffi::c_void as *mut WebKitWebView,
        r,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    let mut s: *mut std::ffi::c_char = if !v.is_null() {
        jsc_value_to_string(v)
    } else {
        g_strdup_inline(b"(no result)\0" as *const u8 as *const std::ffi::c_char)
    };
    st_passed = (strcmp(
        s,
        b"{\"value\":\"abcD\",\"clicked\":\"clicked\",\"touches\":2}\0" as *const u8
            as *const std::ffi::c_char,
    ) == 0) as i32;
    if !v.is_null() {
        g_object_unref(v as gpointer);
    }
    printf(
        b"self-test page state: %s\n\0" as *const u8 as *const std::ffi::c_char,
        s,
    );
    if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
        g_free_sized(
            s as gpointer,
            (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
        );
    } else {
        g_free(s as gpointer);
    };
}
static mut st_frames: [*mut std::ffi::c_char; 3] =
    [::core::ptr::null::<std::ffi::c_char>() as *mut std::ffi::c_char; 3];
static mut st_frames_ok: i32 = 0;
unsafe extern "C" fn st_frames_read(
    mut o: *mut GObject,
    mut r: *mut GAsyncResult,
    mut slot: gpointer,
) {
    let mut v: *mut JSCValue = webkit_web_view_evaluate_javascript_finish(
        o as *mut ::core::ffi::c_void as *mut WebKitWebView,
        r,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    st_frames[slot as gint as usize] = if !v.is_null() {
        jsc_value_to_string(v)
    } else {
        g_strdup_inline(b"?\0" as *const u8 as *const std::ffi::c_char)
    };
    if !v.is_null() {
        g_object_unref(v as gpointer);
    }
}
unsafe extern "C" fn st_frames_ask(mut slot: i32) {
    webkit_web_view_evaluate_javascript(
        view,
        b"['a','b','channel','function'].map(k => k + '=' + (window.frameState || {})[k]).join(' ')\0"
            as *const u8 as *const std::ffi::c_char,
        -(1 as gssize),
        ::core::ptr::null::<std::ffi::c_char>(),
        ::core::ptr::null::<std::ffi::c_char>(),
        ::core::ptr::null_mut::<GCancellable>(),
        Some(
            st_frames_read
                as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> (),
        ),
        slot as gpointer,
    );
}
unsafe extern "C" fn st_frames_step(mut tick_0: i32) -> gboolean {
    match tick_0 {
        8 => {
            st_frames_ask(0i32);
        }
        9 => {
            article_on = 1i32;
            apply_article(1i32);
        }
        13 => {
            st_frames_ask(1i32);
        }
        14 => {
            article_on = 0i32;
            apply_article(0i32);
        }
        18 => {
            st_frames_ask(2i32);
        }
        19 => {
            static mut want: [*const std::ffi::c_char; 3] = [
                b"a=false b=false channel=undefined function=undefined\0" as *const u8
                    as *const std::ffi::c_char,
                b"a=true b=true channel=undefined function=undefined\0" as *const u8
                    as *const std::ffi::c_char,
                b"a=false b=false channel=undefined function=undefined\0" as *const u8
                    as *const std::ffi::c_char,
            ];
            static mut when: [*const std::ffi::c_char; 3] = [
                b"after the page's attempts\0" as *const u8 as *const std::ffi::c_char,
                b"switched on\0" as *const u8 as *const std::ffi::c_char,
                b"switched off\0" as *const u8 as *const std::ffi::c_char,
            ];
            st_frames_ok = 1i32;
            let mut i: i32 = 0i32;
            while i < 3i32 {
                let mut same: i32 =
                    (g_strcmp0(st_frames[i as usize], want[i as usize]) == 0) as i32;
                if same == 0 {
                    st_frames_ok = 0i32;
                }
                printf(
                    b"self-test frames %s: %s%s\n\0" as *const u8 as *const std::ffi::c_char,
                    when[i as usize],
                    if !st_frames[i as usize].is_null() {
                        st_frames[i as usize] as *const std::ffi::c_char
                    } else {
                        b"(none)\0" as *const u8 as *const std::ffi::c_char
                    },
                    if same != 0 {
                        b"\0" as *const u8 as *const std::ffi::c_char
                    } else {
                        b" WRONG\0" as *const u8 as *const std::ffi::c_char
                    },
                );
                i += 1;
            }
            return FALSE;
        }
        _ => {}
    }
    return TRUE;
}
unsafe extern "C" fn st_next(mut d: gpointer) -> gboolean {
    let mut typed: [*const std::ffi::c_char; 7] = [
        b"a\0" as *const u8 as *const std::ffi::c_char,
        b"b\0" as *const u8 as *const std::ffi::c_char,
        b"c\0" as *const u8 as *const std::ffi::c_char,
        b"Shift\0" as *const u8 as *const std::ffi::c_char,
        b"d\0" as *const u8 as *const std::ffi::c_char,
        b"@\0" as *const u8 as *const std::ffi::c_char,
        b"Delete\0" as *const u8 as *const std::ffi::c_char,
    ];
    let fresh4 = st_step;
    st_step = st_step + 1;
    let mut step: i32 = fresh4;
    if step == 0i32 {
        st_tap_at(250i32 * SCALE, 120i32 * SCALE + BAR);
    } else if step == 1i32 {
        if kb_visible == 0 && {
            let fresh5 = st_wait;
            st_wait = st_wait + 1;
            fresh5 < 3i32
        } {
            st_step -= 1;
            return G_SOURCE_CONTINUE;
        }
        printf(
            b"self-test keyboard after tapping field: %s\n\0" as *const u8
                as *const std::ffi::c_char,
            if kb_visible != 0 {
                b"shown\0" as *const u8 as *const std::ffi::c_char
            } else {
                b"hidden\0" as *const u8 as *const std::ffi::c_char
            },
        );
    } else if step >= 2i32
        && step
            < 2i32
                + (::core::mem::size_of::<[*const std::ffi::c_char; 7]>() as usize)
                    .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as usize)
                    as i32
    {
        let mut k: i32 = ks_find(controls, LW, LH, typed[(step - 2i32) as usize]);
        if k >= 0i32 {
            st_tap_at(k % LW, k / LW);
        }
    } else if step
        == 2i32
            + (::core::mem::size_of::<[*const std::ffi::c_char; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as usize)
                as i32
    {
        st_tap_at(200i32 * SCALE, 230i32 * SCALE + BAR);
    } else if step
        == 3i32
            + (::core::mem::size_of::<[*const std::ffi::c_char; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as usize)
                as i32
    {
        webkit_web_view_evaluate_javascript(
            view,
            b"JSON.stringify({value:document.querySelector('input').value,clicked:document.title,touches:window.touchCount|0})\0"
                as *const u8 as *const std::ffi::c_char,
            -(1 as gssize),
            ::core::ptr::null::<std::ffi::c_char>(),
            ::core::ptr::null::<std::ffi::c_char>(),
            ::core::ptr::null_mut::<GCancellable>(),
            Some(
                st_report
                    as unsafe extern "C" fn(
                        *mut GObject,
                        *mut GAsyncResult,
                        gpointer,
                    ) -> (),
            ),
            NULL_0,
        );
    } else if step
        == 4i32
            + (::core::mem::size_of::<[*const std::ffi::c_char; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as usize)
                as i32
    {
        let mut path: [std::ffi::c_char; 512] = [0; 512];
        snprintf(
            &raw mut path as *mut std::ffi::c_char,
            ::core::mem::size_of::<[std::ffi::c_char; 512]>() as size_t,
            b"%s/self-test.pgm\0" as *const u8 as *const std::ffi::c_char,
            home,
        );
        let mut f: *mut FILE = fopen(
            &raw mut path as *mut std::ffi::c_char,
            b"wb\0" as *const u8 as *const std::ffi::c_char,
        ) as *mut FILE;
        if !f.is_null() {
            fprintf(
                f,
                b"P5\n%d %d\n255\n\0" as *const u8 as *const std::ffi::c_char,
                PW,
                PH,
            );
            let mut i: i32 = 0i32;
            while i < PW * PH {
                fputc(
                    *fb.offset(
                        (i as size_t)
                            .wrapping_mul(4 as size_t)
                            .wrapping_add(1 as size_t) as isize,
                    ) as i32,
                    f,
                );
                i += 1;
            }
            fclose(f);
        }
        article_on = 0i32;
        webkit_web_view_load_uri(
            view,
            b"file:///opt/kosurf/articles/test/top.html\0" as *const u8 as *const gchar,
        );
    } else if st_frames_step(
        step - 5i32
            - (::core::mem::size_of::<[*const std::ffi::c_char; 7]>() as usize)
                .wrapping_div(::core::mem::size_of::<*const std::ffi::c_char>() as usize)
                as i32,
    ) == 0
    {
        g_main_loop_quit(loop_0);
        return G_SOURCE_REMOVE;
    }
    return G_SOURCE_CONTINUE;
}
unsafe extern "C" fn dump_panel(mut name: *const std::ffi::c_char) {
    let mut path: *mut std::ffi::c_char =
        g_strdup_printf(b"%s/%s.pgm\0" as *const u8 as *const gchar, home, name)
            as *mut std::ffi::c_char;
    let _drop_path = Release(path.cast(), g_free);
    let mut f: *mut FILE =
        fopen(path, b"wb\0" as *const u8 as *const std::ffi::c_char) as *mut FILE;
    if f.is_null() {
        return;
    }
    fprintf(
        f,
        b"P5\n%d %d\n255\n\0" as *const u8 as *const std::ffi::c_char,
        PW,
        PH,
    );
    let mut i: i32 = 0i32;
    while i < PW * PH {
        fputc(
            *fb.offset(
                (i as size_t)
                    .wrapping_mul(4 as size_t)
                    .wrapping_add(1 as size_t) as isize,
            ) as i32,
            f,
        );
        i += 1;
    }
    fclose(f);
    printf(
        b"ui-test: %s\n\0" as *const u8 as *const std::ffi::c_char,
        name,
    );
}
unsafe extern "C" fn ui_test_channel(
    mut o: *mut GObject,
    mut r: *mut GAsyncResult,
    mut world: gpointer,
) {
    let mut v: *mut JSCValue = webkit_web_view_evaluate_javascript_finish(
        o as *mut ::core::ffi::c_void as *mut WebKitWebView,
        r,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    let mut s: *mut std::ffi::c_char = if !v.is_null() {
        jsc_value_to_string(v)
    } else {
        ::core::ptr::null_mut::<std::ffi::c_char>()
    };
    let _drop_s = Release(s.cast(), g_free);
    if !v.is_null() {
        g_object_unref(v as gpointer);
    }
    printf(
        b"ui-test: article channel in %s world: %s\n\0" as *const u8 as *const std::ffi::c_char,
        world as *const std::ffi::c_char,
        if !s.is_null() {
            s as *const std::ffi::c_char
        } else {
            b"?\0" as *const u8 as *const std::ffi::c_char
        },
    );
}
unsafe extern "C" fn ui_test_article_marked(
    mut o: *mut GObject,
    mut r: *mut GAsyncResult,
    mut d: gpointer,
) {
    let mut v: *mut JSCValue = webkit_web_view_evaluate_javascript_finish(
        o as *mut ::core::ffi::c_void as *mut WebKitWebView,
        r,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    let mut s: *mut std::ffi::c_char = if !v.is_null() {
        jsc_value_to_string(v)
    } else {
        ::core::ptr::null_mut::<std::ffi::c_char>()
    };
    let _drop_s = Release(s.cast(), g_free);
    if !v.is_null() {
        g_object_unref(v as gpointer);
    }
    printf(
        b"ui-test: page in Article mode: %s\n\0" as *const u8 as *const std::ffi::c_char,
        if !s.is_null() {
            s as *const std::ffi::c_char
        } else {
            b"?\0" as *const u8 as *const std::ffi::c_char
        },
    );
}
unsafe extern "C" fn ui_test_article_mark(mut d: gpointer) -> gboolean {
    webkit_web_view_evaluate_javascript(
        view,
        b"String(document.documentElement.hasAttribute('data-kosurf-article'))\0" as *const u8
            as *const std::ffi::c_char,
        -(1 as gssize),
        ::core::ptr::null::<std::ffi::c_char>(),
        ::core::ptr::null::<std::ffi::c_char>(),
        ::core::ptr::null_mut::<GCancellable>(),
        Some(
            ui_test_article_marked
                as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> (),
        ),
        NULL_0,
    );
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn ui_test_step(mut d: gpointer) -> gboolean {
    static mut step: i32 = 0;
    static mut waited: i32 = 0;
    if step == 0i32 && loading != 0 && {
        let fresh6 = waited;
        waited = waited + 1;
        fresh6 < 60i32
    } {
        return G_SOURCE_CONTINUE;
    }
    let fresh7 = step;
    step = step + 1;
    match fresh7 {
        0 => {
            dump_panel(b"ui-bar\0" as *const u8 as *const std::ffi::c_char);
            ui_command(
                b"menu\0" as *const u8 as *const std::ffi::c_char,
                b"open\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        1 => {
            dump_panel(b"ui-menu\0" as *const u8 as *const std::ffi::c_char);
            ui_command(
                b"menu\0" as *const u8 as *const std::ffi::c_char,
                b"orientation\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        2 => {
            dump_panel(b"ui-picker\0" as *const u8 as *const std::ffi::c_char);
            ui_command(
                b"menu\0" as *const u8 as *const std::ffi::c_char,
                b"close\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        3 => {
            dump_panel(b"ui-closed\0" as *const u8 as *const std::ffi::c_char);
            ui_command(
                b"article\0" as *const u8 as *const std::ffi::c_char,
                b"on\0" as *const u8 as *const std::ffi::c_char,
            );
            g_timeout_add(
                3000 as guint,
                Some(ui_test_article_mark as unsafe extern "C" fn(gpointer) -> gboolean),
                NULL_0,
            );
        }
        4 => {
            dump_panel(b"ui-article\0" as *const u8 as *const std::ffi::c_char);
            ui_command(
                b"article\0" as *const u8 as *const std::ffi::c_char,
                b"off\0" as *const u8 as *const std::ffi::c_char,
            );
            let mut w: i32 = 0i32;
            while w < 2i32 {
                webkit_web_view_evaluate_javascript(
                    view,
                    b"typeof (window.webkit && webkit.messageHandlers && webkit.messageHandlers.kosurfArticle)\0"
                        as *const u8 as *const std::ffi::c_char,
                    -(1 as gssize),
                    if w != 0 {
                        b"kosurf-article\0" as *const u8 as *const std::ffi::c_char
                    } else {
                        ::core::ptr::null::<std::ffi::c_char>()
                    },
                    ::core::ptr::null::<std::ffi::c_char>(),
                    ::core::ptr::null_mut::<GCancellable>(),
                    Some(
                        ui_test_channel
                            as unsafe extern "C" fn(
                                *mut GObject,
                                *mut GAsyncResult,
                                gpointer,
                            ) -> (),
                    ),
                    (if w != 0 {
                        b"kosurf\0" as *const u8 as *const std::ffi::c_char
                    } else {
                        b"page\0" as *const u8 as *const std::ffi::c_char
                    }) as gpointer,
                );
                w += 1;
            }
        }
        5 => {
            ui_command(
                b"fullscreen\0" as *const u8 as *const std::ffi::c_char,
                b"\0" as *const u8 as *const std::ffi::c_char,
            );
        }
        6 => {
            dump_panel(b"ui-fullscreen\0" as *const u8 as *const std::ffi::c_char);
            set_fullscreen(0i32);
        }
        7 => {
            kill(getpid(), SIGWINCH);
        }
        8 => {
            dump_panel(b"ui-asleep\0" as *const u8 as *const std::ffi::c_char);
            kill(getpid(), SIGUSR2);
        }
        9 => {
            dump_panel(b"ui-awake\0" as *const u8 as *const std::ffi::c_char);
        }
        _ => {
            printf(b"ui-test: native controls\n\0" as *const u8 as *const std::ffi::c_char);
            g_main_loop_quit(loop_0);
            return G_SOURCE_REMOVE;
        }
    }
    return G_SOURCE_CONTINUE;
}
unsafe extern "C" fn on_bench_title(mut o: *mut GObject, mut p: *mut GParamSpec, mut d: gpointer) {
    let mut t: *const std::ffi::c_char =
        webkit_web_view_get_title(o as *mut ::core::ffi::c_void as *mut WebKitWebView)
            as *const std::ffi::c_char;
    if !t.is_null()
        && strncmp(
            t,
            b"result: \0" as *const u8 as *const std::ffi::c_char,
            8 as size_t,
        ) == 0
    {
        printf(
            b"bench %s\n\0" as *const u8 as *const std::ffi::c_char,
            t.offset(8i32 as isize),
        );
        g_main_loop_quit(loop_0);
    }
}
unsafe extern "C" fn st_loaded(
    mut v: *mut WebKitWebView,
    mut ev: WebKitLoadEvent,
    mut d: gpointer,
) {
    static mut started: i32 = 0;
    if ev as u32 == WEBKIT_LOAD_FINISHED as i32 as u32 && {
        let fresh8 = started;
        started = started + 1;
        fresh8 == 0
    } {
        g_timeout_add(
            1500 as guint,
            Some(st_next as unsafe extern "C" fn(gpointer) -> gboolean),
            NULL_0,
        );
    }
}
static mut first_address: *const std::ffi::c_char = ::core::ptr::null::<std::ffi::c_char>();
static mut first_direct: gboolean = 0;
unsafe extern "C" fn start_browsing() {
    if switching != 0 {
        return;
    }
    if block_pending != 0 {
        block_holds_start = 1;
        return;
    }
    profile_ready = TRUE as gboolean;
    if first_direct != 0 {
        webkit_web_view_load_uri(view, first_address as *const gchar);
    } else if !first_address.is_null() && *first_address as i32 != 0 {
        go_to(first_address);
    } else {
        webkit_web_view_load_uri(view, start_page as *const gchar);
    };
}
unsafe extern "C" fn artifact_cookies_removed(
    mut o: *mut GObject,
    mut r: *mut GAsyncResult,
    mut d: gpointer,
) {
    webkit_website_data_manager_remove_finish(
        o as *mut ::core::ffi::c_void as *mut WebKitWebsiteDataManager,
        r,
        ::core::ptr::null_mut::<*mut GError>(),
    );
    start_browsing();
}
unsafe extern "C" fn artifact_cookies_found(
    mut o: *mut GObject,
    mut r: *mut GAsyncResult,
    mut d: gpointer,
) {
    let mut m: *mut WebKitWebsiteDataManager =
        o as *mut ::core::ffi::c_void as *mut WebKitWebsiteDataManager;
    let mut records: *mut GList =
        webkit_website_data_manager_fetch_finish(m, r, ::core::ptr::null_mut::<*mut GError>());
    let mut artifact: *mut GList = ::core::ptr::null_mut::<GList>();
    let mut l: *mut GList = records;
    while !l.is_null() {
        let mut name: *const std::ffi::c_char =
            webkit_website_data_get_name((*l).data as *mut WebKitWebsiteData);
        if !name.is_null()
            && (strcmp(
                name,
                b"claudeusercontent.com\0" as *const u8 as *const std::ffi::c_char,
            ) == 0
                || (if 0 != 0 {
                    ({
                        let _str: *const std::ffi::c_char = name;
                        let _suffix: *const std::ffi::c_char =
                            b".claudeusercontent.com\0" as *const u8 as *const std::ffi::c_char;
                        let mut _result: gboolean = FALSE;
                        if _str.is_null() || _suffix.is_null() {
                            _result =
                                g_str_has_suffix(_str as *const gchar, _suffix as *const gchar);
                        } else {
                            let _str_len: size_t =
                                strlen(_str.offset(_str.is_null() as i32 as isize)) as size_t;
                            let _suffix_len: size_t =
                                strlen(_suffix.offset(_suffix.is_null() as i32 as isize)) as size_t;
                            if _str_len >= _suffix_len {
                                _result = (memcmp(
                                    _str.offset(_str_len as isize)
                                        .offset(-(_suffix_len as isize))
                                        as *const ::core::ffi::c_void,
                                    _suffix.offset(_suffix.is_null() as i32 as isize)
                                        as *const ::core::ffi::c_void,
                                    _suffix_len,
                                ) == 0i32) as i32
                                    as gboolean;
                            }
                        }
                        _result
                    })
                } else {
                    g_str_has_suffix(
                        name as *const gchar,
                        b".claudeusercontent.com\0" as *const u8 as *const gchar,
                    )
                }) != 0)
        {
            artifact = g_list_prepend(artifact, (*l).data);
        }
        l = (*l).next;
    }
    if !artifact.is_null() {
        printf(b"removing the artifact site's cookies\n\0" as *const u8 as *const std::ffi::c_char);
        webkit_website_data_manager_remove(
            m,
            WEBKIT_WEBSITE_DATA_COOKIES,
            artifact,
            ::core::ptr::null_mut::<GCancellable>(),
            Some(
                artifact_cookies_removed
                    as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> (),
            ),
            NULL_0,
        );
    } else {
        start_browsing();
    }
    g_list_free(artifact);
    g_list_free_full(
        records,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut WebKitWebsiteData) -> ()>,
            GDestroyNotify,
        >(Some(
            webkit_website_data_unref as unsafe extern "C" fn(*mut WebKitWebsiteData) -> (),
        )),
    );
}
unsafe extern "C" fn forget_artifact_cookies(mut m: *mut WebKitWebsiteDataManager) {
    webkit_website_data_manager_fetch(
        m,
        WEBKIT_WEBSITE_DATA_COOKIES,
        ::core::ptr::null_mut::<GCancellable>(),
        Some(
            artifact_cookies_found
                as unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, gpointer) -> (),
        ),
        NULL_0,
    );
}
static mut session: *mut WebKitNetworkSession =
    ::core::ptr::null::<WebKitNetworkSession>() as *mut WebKitNetworkSession;
static mut pending_url: *mut std::ffi::c_char =
    ::core::ptr::null::<std::ffi::c_char>() as *mut std::ffi::c_char;
unsafe extern "C" fn init_engine(mut address: *const std::ffi::c_char) -> gboolean {
    if !wpe_loader_init(b"libWPEBackend-fdo-1.0.so.1\0" as *const u8 as *const std::ffi::c_char)
        || !wpe_fdo_initialize_shm()
    {
        fprintf(
            stderr,
            b"WPE backend failed\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return FALSE;
    }
    exportable = wpe_view_backend_exportable_fdo_create(
        &raw const client,
        NULL_0,
        (LW / SCALE) as uint32_t,
        (view_h / SCALE) as uint32_t,
    );
    vb = wpe_view_backend_exportable_fdo_get_view_backend(exportable);
    let mut s: *mut WebKitSettings = webkit_settings_new();
    webkit_settings_set_enable_smooth_scrolling(s, FALSE);
    webkit_settings_set_enable_write_console_messages_to_stdout(s, selftest as gboolean);
    let mut content: *mut WebKitUserContentManager = webkit_user_content_manager_new();
    let _drop_content = Release(content.cast(), g_object_unref);
    session = open_session();
    artifact_requested = (selftest == 0 && is_artifact_url(address) != 0) as i32 as gboolean;
    if artifact_requested != 0 {
        artifact_mode = install_artifact_filter(content, s);
        fprintf(
            stderr,
            b"artifact compatibility %s\n\0" as *const u8 as *const std::ffi::c_char,
            if artifact_mode != 0 {
                b"enabled\0" as *const u8 as *const std::ffi::c_char
            } else {
                b"unavailable\0" as *const u8 as *const std::ffi::c_char
            },
        );
        if artifact_mode != 0 {
            retry_uri = g_strdup_inline(address);
            webkit_cookie_manager_set_accept_policy(
                webkit_network_session_get_cookie_manager(session),
                WEBKIT_COOKIE_POLICY_ACCEPT_ALWAYS,
            );
        }
    }
    // Recent pages stay in memory, so Back shows them without loading again.
    // An artifact session keeps its strict rules and starts every page afresh.
    webkit_settings_set_enable_page_cache(s, (artifact_requested == 0) as gboolean);
    let mut context: *mut WebKitWebContext = open_context();
    if selftest == 0 {
        browser_cache_start(context, session, home);
    }
    view = g_object_new(
        webkit_web_view_get_type(),
        b"backend\0" as *const u8 as *const gchar,
        webkit_web_view_backend_new(vb, None, NULL_0),
        b"settings\0" as *const u8 as *const std::ffi::c_char,
        s,
        b"network-session\0" as *const u8 as *const std::ffi::c_char,
        session,
        b"web-context\0" as *const u8 as *const std::ffi::c_char,
        context,
        b"user-content-manager\0" as *const u8 as *const std::ffi::c_char,
        content,
        NULL_0,
    ) as *mut WebKitWebView;
    wpe_view_backend_dispatch_set_device_scale_factor(vb, SCALE as ::core::ffi::c_float);
    wpe_view_backend_add_activity_state(
        vb,
        (wpe_view_activity_state_visible as i32
            | wpe_view_activity_state_focused as i32
            | wpe_view_activity_state_in_window as i32) as uint32_t,
    );
    g_signal_connect_data(
        view as gpointer,
        b"load-changed\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut WebKitWebView, WebKitLoadEvent, gpointer) -> ()>,
            GCallback,
        >(Some(
            on_load as unsafe extern "C" fn(*mut WebKitWebView, WebKitLoadEvent, gpointer) -> (),
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
    g_signal_connect_data(
        view as gpointer,
        b"load-failed\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut WebKitWebView,
                    WebKitLoadEvent,
                    *const std::ffi::c_char,
                    *mut GError,
                    gpointer,
                ) -> gboolean,
            >,
            GCallback,
        >(Some(
            on_load_failed
                as unsafe extern "C" fn(
                    *mut WebKitWebView,
                    WebKitLoadEvent,
                    *const std::ffi::c_char,
                    *mut GError,
                    gpointer,
                ) -> gboolean,
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
    g_signal_connect_data(
        view as gpointer,
        b"create\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut WebKitWebView,
                    *mut WebKitNavigationAction,
                    gpointer,
                ) -> *mut WebKitWebView,
            >,
            GCallback,
        >(Some(
            on_create
                as unsafe extern "C" fn(
                    *mut WebKitWebView,
                    *mut WebKitNavigationAction,
                    gpointer,
                ) -> *mut WebKitWebView,
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
    g_signal_connect_data(
        view as gpointer,
        b"web-process-terminated\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<
                unsafe extern "C" fn(
                    *mut WebKitWebView,
                    WebKitWebProcessTerminationReason,
                    gpointer,
                ) -> (),
            >,
            GCallback,
        >(Some(
            on_crash
                as unsafe extern "C" fn(
                    *mut WebKitWebView,
                    WebKitWebProcessTerminationReason,
                    gpointer,
                ) -> (),
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
    g_signal_connect_data(
        view as gpointer,
        b"notify::uri\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut GObject, *mut GParamSpec, gpointer) -> ()>,
            GCallback,
        >(Some(
            on_uri as unsafe extern "C" fn(*mut GObject, *mut GParamSpec, gpointer) -> (),
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
    g_signal_connect_data(
        view as gpointer,
        b"notify::title\0" as *const u8 as *const gchar,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut GObject, *mut GParamSpec, gpointer) -> ()>,
            GCallback,
        >(Some(
            on_title as unsafe extern "C" fn(*mut GObject, *mut GParamSpec, gpointer) -> (),
        )),
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
        None,
        G_CONNECT_DEFAULT,
    );
    page_content = content;
    start_blocking();
    open_article_channel(content);
    install_article_script();
    if artifact_mode != 0 {
        g_signal_connect_data(
            view as gpointer,
            b"resource-load-started\0" as *const u8 as *const gchar,
            ::core::mem::transmute::<
                Option<
                    unsafe extern "C" fn(
                        *mut WebKitWebView,
                        *mut WebKitWebResource,
                        *mut WebKitURIRequest,
                        gpointer,
                    ) -> (),
                >,
                GCallback,
            >(Some(
                artifact_resource_started
                    as unsafe extern "C" fn(
                        *mut WebKitWebView,
                        *mut WebKitWebResource,
                        *mut WebKitURIRequest,
                        gpointer,
                    ) -> (),
            )),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            None,
            G_CONNECT_DEFAULT,
        );
    }
    return TRUE;
}
unsafe extern "C" fn warm_engine(mut unused: gpointer) -> gboolean {
    if !view.is_null() || asleep != 0 || switching != 0 {
        return G_SOURCE_REMOVE;
    }
    profile_ready = FALSE as gboolean;
    if init_engine(start_page) == 0 {
        g_main_loop_quit(loop_0);
        return G_SOURCE_REMOVE;
    }
    forget_artifact_cookies(webkit_network_session_get_website_data_manager(session));
    return G_SOURCE_REMOVE;
}
unsafe extern "C" fn navigate(mut uri: *const std::ffi::c_char) {
    if switch_browser(uri) != 0 || artifact_mode != 0 && is_artifact_url(uri) == 0 {
        return;
    }
    if !view.is_null() && profile_ready != 0 {
        webkit_web_view_load_uri(view, uri as *const gchar);
        return;
    }
    if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
        g_free_sized(
            pending_url as gpointer,
            (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
        );
    } else {
        g_free(pending_url as gpointer);
    };
    pending_url = g_strdup_inline(uri);
    home_origin = TRUE as gboolean;
    first_direct = TRUE as gboolean;
    first_address = pending_url;
    if view.is_null() {
        warm_engine(NULL_0);
    }
}
#[export_name = "main"]
pub unsafe extern "C" fn main_0(mut argc: i32, mut argv: *mut *mut std::ffi::c_char) -> i32 {
    let mut bench: i32 = (argc > 1i32
        && strcmp(
            *argv.offset(1i32 as isize),
            b"--bench\0" as *const u8 as *const std::ffi::c_char,
        ) == 0) as i32;
    let mut uitest: i32 = (argc > 1i32
        && strcmp(
            *argv.offset(1i32 as isize),
            b"--ui-test\0" as *const u8 as *const std::ffi::c_char,
        ) == 0) as i32;
    selftest = (bench != 0
        || uitest != 0
        || argc > 1i32
            && strcmp(
                *argv.offset(1i32 as isize),
                b"--self-test\0" as *const u8 as *const std::ffi::c_char,
            ) == 0) as i32;
    let mut resuming: gboolean = (argc > 1i32
        && strcmp(
            *argv.offset(1i32 as isize),
            b"--resume\0" as *const u8 as *const std::ffi::c_char,
        ) == 0) as i32;
    let mut resumed: *mut std::ffi::c_char = if resuming != 0 {
        read_switch()
    } else {
        ::core::ptr::null_mut::<std::ffi::c_char>()
    };
    let _drop_resumed = Release(resumed.cast(), g_free);
    let mut address: *const std::ffi::c_char = if resuming != 0 {
        resumed
    } else if argc > 1i32 {
        *argv.offset(1i32 as isize)
    } else {
        ::core::ptr::null_mut::<std::ffi::c_char>()
    };
    if argc > 2i32
        && strcmp(
            *argv.offset(1i32 as isize),
            b"--ui-test\0" as *const u8 as *const std::ffi::c_char,
        ) == 0
    {
        address = *argv.offset(2i32 as isize);
    }
    setvbuf(
        stdout,
        ::core::ptr::null_mut::<std::ffi::c_char>(),
        _IOLBF,
        0 as size_t,
    );
    if !getenv(b"KOSURF_HOME\0" as *const u8 as *const std::ffi::c_char).is_null() {
        home = getenv(b"KOSURF_HOME\0" as *const u8 as *const std::ffi::c_char);
    }
    rotation = if !getenv(b"KOSURF_ROTATION\0" as *const u8 as *const std::ffi::c_char).is_null() {
        atoi(getenv(
            b"KOSURF_ROTATION\0" as *const u8 as *const std::ffi::c_char,
        ))
    } else {
        0i32
    };
    if rotation != 90i32 && rotation != 180i32 && rotation != 270i32 {
        rotation = 0i32;
    }
    let mut saved_orientation: *mut std::ffi::c_char =
        read_setting(b"orientation\0" as *const u8 as *const std::ffi::c_char);
    let _drop_saved_orientation = Release(saved_orientation.cast(), g_free);
    if !orientation_named(saved_orientation).is_null() {
        orientation_mode = orientation_named(saved_orientation);
    }
    let mut saved_article: *mut std::ffi::c_char =
        read_setting(b"article\0" as *const u8 as *const std::ffi::c_char);
    let _drop_saved_article = Release(saved_article.cast(), g_free);
    article_on = (!saved_article.is_null()
        && strcmp(
            saved_article,
            b"on\0" as *const u8 as *const std::ffi::c_char,
        ) == 0) as i32;
    let mut saved_blocking: *mut std::ffi::c_char =
        read_setting(b"blocking\0" as *const u8 as *const std::ffi::c_char);
    let _drop_saved_blocking = Release(saved_blocking.cast(), g_free);
    block_on = (saved_blocking.is_null()
        || strcmp(
            saved_blocking,
            b"off\0" as *const u8 as *const std::ffi::c_char,
        ) != 0) as i32;
    rotation = choose_rotation();
    if g_file_get_contents(
        b"/opt/kosurf/ui/article.js\0" as *const u8 as *const gchar,
        &raw mut article_script,
        ::core::ptr::null_mut::<gsize>(),
        ::core::ptr::null_mut::<*mut GError>(),
    ) == 0
    {
        fprintf(
            stderr,
            b"no ui/article.js: Article mode is off\n\0" as *const u8 as *const std::ffi::c_char,
        );
    }
    setenv(
        b"LIBGL_ALWAYS_SOFTWARE\0" as *const u8 as *const std::ffi::c_char,
        b"1\0" as *const u8 as *const std::ffi::c_char,
        1i32,
    );
    setenv(
        b"WEBKIT_SKIA_ENABLE_CPU_RENDERING\0" as *const u8 as *const std::ffi::c_char,
        b"1\0" as *const u8 as *const std::ffi::c_char,
        1i32,
    );
    setenv(
        b"WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS\0" as *const u8 as *const std::ffi::c_char,
        b"1\0" as *const u8 as *const std::ffi::c_char,
        1i32,
    );
    if FT_Init_FreeType(&raw mut ft) != 0
        || FT_New_Face(
            ft,
            b"/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf\0" as *const u8
                as *const std::ffi::c_char,
            0 as FT_Long,
            &raw mut face,
        ) != 0
        || FT_New_Face(
            ft,
            b"/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf\0" as *const u8
                as *const std::ffi::c_char,
            0 as FT_Long,
            &raw mut bold,
        ) != 0
    {
        fprintf(
            stderr,
            b"fonts missing\n\0" as *const u8 as *const std::ffi::c_char,
        );
        return 4i32;
    }
    open_screen();
    view_h = LH - BAR;
    fill(0i32, 0i32, LW, LH, 255i32);
    if resuming == 0 {
        present(0i32, 0i32, LW, LH);
        if ek.clean.is_some() {
            ek.clean.expect("non-null function pointer")(1i32);
        }
    }
    let mut lazy: gboolean = (selftest == 0
        && (address.is_null() || *address == 0 || strcmp(address, start_page) == 0))
        as i32;
    if selftest == 0 {
        browser = ks_open(home);
    }
    if lazy != 0 {
        native_home = 1i32;
        profile_ready = TRUE as gboolean;
    } else if init_engine(address) == 0 {
        return 4i32;
    }
    controls = ks_controls_new();
    if bench == 0 {
        ui_update();
    }
    loop_0 = g_main_loop_new(::core::ptr::null_mut::<GMainContext>(), FALSE);
    g_unix_signal_add(
        SIGTERM,
        Some(on_signal as unsafe extern "C" fn(gpointer) -> gboolean),
        NULL_0,
    );
    g_unix_signal_add(
        SIGINT,
        Some(on_signal as unsafe extern "C" fn(gpointer) -> gboolean),
        NULL_0,
    );
    g_unix_signal_add(
        SIGWINCH,
        Some(on_sleep as unsafe extern "C" fn(gpointer) -> gboolean),
        NULL_0,
    );
    g_unix_signal_add(
        SIGUSR2,
        Some(on_wake as unsafe extern "C" fn(gpointer) -> gboolean),
        NULL_0,
    );
    schedule_refresh();
    if bench != 0 {
        g_signal_connect_data(
            view as gpointer,
            b"notify::title\0" as *const u8 as *const gchar,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut GObject, *mut GParamSpec, gpointer) -> ()>,
                GCallback,
            >(Some(
                on_bench_title
                    as unsafe extern "C" fn(*mut GObject, *mut GParamSpec, gpointer) -> (),
            )),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            None,
            G_CONNECT_DEFAULT,
        );
        webkit_web_view_load_uri(
            view,
            b"file:///opt/kosurf/bench.html\0" as *const u8 as *const gchar,
        );
    } else if uitest != 0 {
        g_timeout_add(
            7000 as guint,
            Some(ui_test_step as unsafe extern "C" fn(gpointer) -> gboolean),
            NULL_0,
        );
        webkit_web_view_load_uri(
            view,
            if !address.is_null() && argc > 2i32 {
                *argv.offset(2i32 as isize) as *const gchar
            } else {
                start_page as *const gchar
            },
        );
    } else if selftest != 0 {
        resume_failures = check_resume_addresses();
        g_signal_connect_data(
            view as gpointer,
            b"load-changed\0" as *const u8 as *const gchar,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut WebKitWebView, WebKitLoadEvent, gpointer) -> ()>,
                GCallback,
            >(Some(
                st_loaded
                    as unsafe extern "C" fn(*mut WebKitWebView, WebKitLoadEvent, gpointer) -> (),
            )),
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            None,
            G_CONNECT_DEFAULT,
        );
        webkit_web_view_load_uri(
            view,
            b"file:///opt/kosurf/self-test.html\0" as *const u8 as *const gchar,
        );
    } else {
        open_input();
        if touch_fd < 0i32 {
            fprintf(
                stderr,
                b"no touch screen\n\0" as *const u8 as *const std::ffi::c_char,
            );
            return 6i32;
        }
        if lazy != 0 {
            remember_library(start_page);
            show_home();
            if getenv(b"KOSURF_LAZY_WEBKIT\0" as *const u8 as *const std::ffi::c_char).is_null() {
                g_idle_add(
                    Some(warm_engine as unsafe extern "C" fn(gpointer) -> gboolean),
                    NULL_0,
                );
            }
        } else {
            first_address = address;
            first_direct = (artifact_requested != 0 || !resumed.is_null()) as i32 as gboolean;
            if artifact_mode != 0 {
                start_browsing();
            } else {
                forget_artifact_cookies(webkit_network_session_get_website_data_manager(session));
            }
        }
    }
    g_main_loop_run(loop_0);
    if artifact_mode != 0 {
        webkit_cookie_manager_set_accept_policy(
            webkit_network_session_get_cookie_manager(session),
            WEBKIT_COOKIE_POLICY_ACCEPT_NO_THIRD_PARTY,
        );
    }
    if visit_timer != 0 {
        g_source_remove(visit_timer);
        remember_visit(NULL_0);
    }
    ks_controls_drop(controls);
    controls = ::core::ptr::null_mut::<Controls>();
    if !session.is_null() {
        g_object_unref(session as gpointer);
    }
    if (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize != -(1i32) as size_t {
        g_free_sized(
            pending_url as gpointer,
            (if 0i32 & 2 == 0 { -1isize } else { 0isize }) as usize,
        );
    } else {
        g_free(pending_url as gpointer);
    };
    ks_close(browser);
    browser = ::core::ptr::null_mut::<Browser>();
    if switching != 0 {
        if ek.close.is_some() {
            ek.close.expect("non-null function pointer")();
        }
        return SWITCH_STATUS;
    }
    if selftest == 0 {
        write_handoff();
    }
    goodbye();
    printf(
        b"%lld closed (%s) after %d frames\n\0" as *const u8 as *const std::ffi::c_char,
        now_ms(),
        quit_reason,
        frames,
    );
    return if selftest != 0
        && (page_stopped != 0
            || resume_failures != 0
            || bench == 0 && uitest == 0 && (st_passed == 0 || st_frames_ok == 0))
    {
        7i32
    } else {
        0i32
    };
}
pub const FALSE: i32 = 0i32;
pub const TRUE: i32 = (FALSE == 0) as i32;

#[path = "browser.rs"]
mod browser_ui;
mod render;
include!("bridge.rs");
