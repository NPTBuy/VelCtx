"use strict";

(() => {
  const STORAGE_KEY = "velctx_lang";

  const DICTS = {
    vi: {
      brandNote: "Gộp mã nguồn sạch cho AI",
      authorCredit: "Tên tác giả: Phạm Ngọc Trí",
      dropOverlayTitle: "Thả thư mục vào đây để thêm vào VelCtx",
      dropOverlaySub: "Chỉ các thư mục hợp lệ sẽ được quét",

      btnAddFolder: "Thêm thư mục",
      btnAddFolderTitle: "Thêm thư mục nguồn (Ctrl+O)",
      btnRescan: "Quét lại",
      btnRescanTitle: "Quét lại thư mục nguồn (F5)",
      btnClearRoots: "Xóa hết",
      btnSettings: "Cài đặt",
      btnClose: "Đóng",
      btnCancel: "Hủy",
      btnSaveApply: "Lưu & Áp dụng",
      btnResetDefault: "Khôi phục mặc định",
      btnCopy: "Chép Clipboard",
      btnCopyTitle: "Chép vào Clipboard (Ctrl+Shift+C)",
      btnSave: "Lưu file...",
      btnSaveTitle: "Lưu thành tệp (Ctrl+S)",
      btnSelectAll: "Chọn tất cả",
      btnDeselectAll: "Bỏ chọn",
      btnResetFilter: "Xóa bộ lọc",
      btnUncheck: "Bỏ chọn",

      ariaSourcesList: "Danh sách thư mục nguồn",
      ariaBrowsePane: "Duyệt tệp và danh sách bỏ qua",
      ariaTablist: "Chế độ xem danh sách tệp",
      ariaFileTree: "Cây thư mục nguồn",
      ariaConfigPreview: "Cấu hình xuất và xem trước nội dung",
      ariaMetrics: "Thống kê bản gộp hiện tại",
      ariaPreviewMode: "Chế độ xem trước tệp",
      ariaLangSwitch: "Chuyển ngôn ngữ giao diện",
      ariaDismissError: "Đóng thông báo lỗi",
      ariaClearFilter: "Xóa từ khóa lọc",
      ariaCompactHelp: "Giải thích các mức tiết kiệm token",
      ariaCloseHelp: "Đóng hộp thoại hướng dẫn",
      ariaCloseSecret: "Đóng hộp thoại Secret Guard",
      ariaCloseSettings: "Đóng hộp thoại cài đặt",
      ariaRemoveSource: "Gỡ thư mục {path}",
      ariaExpandDir: "Mở thư mục {name}",
      ariaCollapseDir: "Thu gọn thư mục {name}",
      ariaSelectDir: "Chọn thư mục {name}",
      ariaSelectFile: "Chọn tệp {path}",
      ariaUncheckFile: "Bỏ chọn tệp {path}",

      sourcesEmpty:
        'Chưa có thư mục nào. Bấm "Thêm thư mục" hoặc kéo thả thư mục trực tiếp vào cửa sổ.',
      presetBadge: "Preset: {label}",

      tabFiles: "Cây tệp",
      tabHeavy: "Nặng nhất",
      tabSkipped: "Bị bỏ qua",
      filterLabel: "Lọc theo tên tệp hoặc đường dẫn",
      filterPlaceholder: "Lọc tên tệp hoặc đường dẫn...",

      treeLoadingTitle: "Đang quét thư mục trên luồng nền...",
      treeLoadingDesc: "Giao diện vẫn hoạt động bình thường trong khi đọc cấu trúc tệp.",
      treeEmptyInitTitle: "Chưa có tệp nào để hiển thị",
      treeEmptyInitDesc: "Thêm một hoặc nhiều thư mục dự án, hoặc kéo thả thư mục vào cửa sổ.",
      treeEmptyFilterTitle: "Không có tệp nào khớp từ khóa lọc",
      treeEmptyFilterDesc: "Thử từ khóa khác hoặc xóa bộ lọc hiện tại.",
      treeEmptyScanTitle: "Không tìm thấy tệp mã nguồn phù hợp",
      treeEmptyScanDesc: 'Kiểm tra tab "Bị bỏ qua" hoặc điều chỉnh giới hạn kích thước / .gitignore.',

      heavyEmptyTitle: "Chưa có tệp nào được chọn",
      heavyEmptyDesc:
        "Tích chọn tệp ở tab Cây tệp để xem Top 15 tệp chiếm nhiều dung lượng nhất trong gói.",
      skippedEmptyTitle: "Chưa có tệp bị bỏ qua",
      skippedEmptyDesc:
        "Các tệp nhạy cảm (.env, config.json), tệp nhị phân hoặc vượt giới hạn dung lượng sẽ liệt kê tại đây kèm lý do.",

      configFormat: "Định dạng xuất",
      formatTxt: "TXT (<file path>)",
      formatMd: "Markdown (.md)",
      configCompact: "Tiết kiệm token",
      compactRaw: "Nguyên bản",
      compactBasic: "Cơ bản",
      compactMedium: "Trung bình",
      compactUltra: "Siêu tiết kiệm",
      compactSummaryRaw:
        "Nguyên bản (0%): Giữ nguyên 100% ký tự, comment, khoảng trắng và số dòng gốc.",
      compactSummaryBasic:
        "Cơ bản (~10-25%): Xóa khoảng trắng thừa, gộp dòng trống, rút gọn chuỗi base64/SVG dài, giữ nguyên 100% logic.",
      compactSummaryMedium:
        "Trung bình (~30-50%): Xóa comment thường an toàn, bỏ dòng trống code, nén thụt lề {} và JSON, gộp SQL INSERT dài.",
      compactSummaryUltra:
        "Siêu tiết kiệm (~60-85%): Gấp thân hàm dài (>10 dòng) và cắt giữa file dữ liệu dài (>120 dòng), giữ cấu trúc và file config chính.",
      compactLineNumNote: " (Số dòng sẽ đánh theo bản đã rút gọn.)",

      optGitignore: "Tôn trọng .gitignore",
      optLineNumbers: "Đánh số dòng",
      optBinaryTree: "Hiện file nhị phân trong cây",
      optSecretGuard: "Bật Secret Guard",
      optMaxKb: "Giới hạn KB/file",

      previewDefaultTitle: "Xem trước tệp",
      previewRaw: "Xem gốc",
      previewCompacted: "Xem sau tối ưu",
      previewEmptyTitle: "Chưa chọn tệp để xem trước",
      previewEmptyDesc:
        "Bấm vào tên một tệp ở cây bên trái để kiểm tra nội dung đơn lẻ trước khi gộp.",
      previewLoadingTitle: "Đang đọc nội dung tệp...",
      previewErrorTitle: "Không thể đọc tệp",
      previewMeta: "{lines} dòng, {size}{trunc}",
      previewTruncated: " (cắt gọn xem trước)",

      metricSelected: "Đã chọn",
      metricSize: "Dung lượng",
      metricTokens: "Ước lượng token",
      metricFilesCount: "{count} tệp",
      metricEstimating: "~{raw} (đang ước lượng...)",
      metricTokensCompact: "~{raw} -> ~{compacted} tokens ",

      statusScanning: "Đang quét thư mục...",
      statusScanned: "Đã quét {files} tệp hợp lệ, {skipped} tệp bị bỏ qua.",
      statusDuplicateFolder: "Thư mục vừa chọn đã có trong danh sách nguồn.",
      statusDropIgnored:
        "Đã bỏ qua {count} mục không phải thư mục. Hãy kéo thả thư mục nguồn.",
      statusSecretScanning: "Đang quét kiểm tra khóa bí mật (Secret Guard)...",
      statusSecretFound: "Secret Guard phát hiện {count} nguy cơ lộ khóa.",
      statusCopying: "Đang tổng hợp và chép vào Clipboard...",
      statusCopied: "Đã chép {count} tệp ({size}){redact} vào Clipboard.",
      statusSaving: "Đang ghi trực tiếp xuống đĩa...",
      statusSaved: "Đã lưu {count} tệp ({size}){redact} tại {path}",
      statusRedactedTag: " (đã che bí mật)",
      statusExcludedAll:
        "Đã bỏ chọn toàn bộ tệp chứa khóa; không còn tệp nào để xuất.",
      statusConfigSaved: "Đã lưu cài đặt vào %APPDATA%\\VelCtx\\config.json.",
      statusConfigReset: "Đã khôi phục cài đặt mặc định.",

      dialogOpenFolderTitle: "Chọn thư mục mã nguồn",
      dialogSaveFileTitle: "Lưu tệp gộp VelCtx",
      dialogConfirmLargeTitle: "Xác nhận chép dung lượng lớn",
      dialogConfirmLargeBody:
        "Tổng dung lượng dự kiến khoảng {size} (vượt ngưỡng 5 MB). Chép dữ liệu quá lớn vào Clipboard có thể gây chậm ứng dụng nhận dán. Bạn có muốn tiếp tục không?",
      dialogConfirmLargeOk: "Vẫn chép vào Clipboard",

      helpTitle: "Hướng dẫn các mức tiết kiệm token",
      helpEstRaw: "Giảm 0%",
      helpEstBasic: "Giảm ~10-25%",
      helpEstMedium: "Giảm ~30-50%",
      helpEstUltra: "Giảm ~60-85%",
      helpActiveBadge: "Đang chọn",
      helpLabelAction: "Xử lý chính",
      helpLabelTradeoff: "Đánh đổi thực tế",
      helpLabelWhen: "Khi nào nên dùng",

      helpRawAction:
        "Giữ nguyên nội dung gốc 100%, không lược bỏ ký tự, chú thích hay định dạng.",
      helpRawTradeoff:
        "Không đánh đổi; giữ nguyên 100% từng ký tự và số dòng gốc.",
      helpRawWhen:
        "Khi cần sửa chính xác từng dòng, so sánh diff, hoặc dự án nhỏ gọn.",

      helpBasicAction:
        "Chuẩn hóa xuống dòng, bỏ khoảng trắng thừa cuối dòng, gộp dòng trống liên tiếp, rút gọn chuỗi base64/SVG dài và không lặp danh sách tệp 2 lần.",
      helpBasicTradeoff:
        "Không đánh đổi về khả năng đọc hiểu; chỉ bỏ khoảng trắng thừa, dòng trống thừa và chuỗi base64/SVG quá dài.",
      helpBasicWhen:
        "Dùng mặc định hằng ngày cho hầu hết dự án (tiết kiệm an toàn, không sai sót).",

      helpMediumAction:
        "Gồm mức Cơ bản, xóa comment thường an toàn theo chuỗi (giữ URL, TODO/FIXME, shebang), bỏ dòng trống code, nén thụt lề ngôn ngữ {} và JSON, gộp khối SQL INSERT dài nhưng giữ 100% DDL và thụt lề Python/YAML.",
      helpMediumTradeoff:
        "Mất comment giải thích thường, mất khớp số dòng 1:1 và rút gọn chuỗi INSERT INTO lặp dài; AI vẫn đọc đủ 100% logic code và cấu trúc DB.",
      helpMediumWhen:
        "Khi dự án vừa đến lớn, muốn hỏi AI về luồng xử lý, sửa lỗi logic hoặc giải thích code mà vẫn tiết kiệm đáng kể token.",

      helpUltraAction:
        "Gồm mức Trung bình, gấp thân hàm/phương thức dài trên 10 dòng thành khung xương, cắt phần giữa tệp văn bản/dữ liệu trên 120 dòng; giữ nguyên tệp cấu hình trọng yếu (package.json, Cargo.toml, tauri.conf.json, *.csproj...) và DDL SQL.",
      helpUltraTradeoff:
        "Gấp gọn thân hàm dài (>10 dòng) và cắt phần giữa file văn bản/dữ liệu dài; AI nắm kiến trúc, liên kết file, chữ ký hàm và schema DB nhưng không thấy chi tiết logic bên trong hàm dài.",
      helpUltraWhen:
        "Khi dự án rất lớn (vượt hạn mức ngữ cảnh) cần AI nắm tổng quan kiến trúc trước, hoặc muốn tìm đúng file cần sửa trước khi xuất riêng vài file đó ở mức Cơ bản/Nguyên bản.",

      helpTipLabel: "Mẹo dùng hiệu quả:",
      helpTipBody:
        "Với dự án lớn, xuất toàn bộ dự án ở mức Siêu tiết kiệm để AI nắm tổng quan kiến trúc và chỉ ra các tệp liên quan, sau đó chỉ chọn riêng vài tệp cần sửa và xuất ở mức Cơ bản hoặc Nguyên bản để đào sâu chi tiết.",

      secretTitle: "Secret Guard: Phát hiện thông tin nhạy cảm",
      secretIntro:
        "Phát hiện {findings} mẫu có thể là khóa bí mật trong {files} tệp đang chọn. Hãy chọn cách xử lý trước khi tiếp tục:",
      secretFootnote:
        "Tệp mã nguồn gốc trên ổ đĩa luôn được giữ nguyên, VelCtx chỉ xử lý trên dữ liệu xuất hoặc chép.",
      secretBtnExclude: "Bỏ các tệp này & Tiếp tục",
      secretBtnRedact: "Che tự động ([REDACTED]) & Tiếp tục",
      secretLocTitle: "{path} (Dòng {line})",

      settingsTitle: "Cài đặt & Preset bộ lọc",
      settingsLangLabel: "Ngôn ngữ giao diện",
      settingsLangVi: "Tiếng Việt (VN)",
      settingsLangEn: "English (EN)",
      settingsPresetLabel: "Preset bộ lọc ngôn ngữ",
      settingsExtraDirsLabel: "Thư mục bỏ qua thêm (phân tách bằng dấu phẩy)",
      settingsExtraExtsLabel: "Đuôi tệp bổ sung (phân tách bằng dấu phẩy)",
      settingsFootnote:
        "Cấu hình và các tùy chọn chính tự động lưu tại %APPDATA%\\VelCtx\\config.json.",

      presetAllLabel: "Tất cả (Mặc định)",
      presetAllDesc: "Bao gồm toàn bộ đuôi mã nguồn và tệp cấu hình chuẩn của VelCtx.",
      presetWebLabel: "Web (HTML/CSS/JS/PHP)",
      presetWebDesc:
        "Ưu tiên: .html, .css, .scss, .js, .ts, .php, .sql, .json, .md, .htaccess",
      presetAspnetLabel: "ASP.NET / C#",
      presetAspnetDesc:
        "Ưu tiên: .cs, .aspx, .ascx, .master, .cshtml, .csproj, .sln, .sql, .js, .css, .json",
      presetRustLabel: "Rust / Tauri",
      presetRustDesc: "Ưu tiên: .rs, .toml, .html, .css, .js, .json, .md",
      presetFlutterLabel: "Flutter / Dart",
      presetFlutterDesc: "Ưu tiên: .dart, .yaml, .yml, .json, .gradle, .md",

      skipSensitive: "Nhạy cảm",
      skipBinary: "Nhị phân",
      skipUnreadable: "Không đọc được (lỗi quyền truy cập)",
      skipTooLarge: "Vượt giới hạn ({actualKb} KB > {limitKb} KB)",

      secGoogleKey: "Khóa Google API",
      secAqKey: "Khóa API AQ",
      secCloudflare: "Token Cloudflare",
      secGithub: "Token GitHub",
      secGithubPat: "GitHub PAT",
      secApiKey: "Khóa API bí mật",
      secSlack: "Token Slack",
      secPrivateKey: "Khóa riêng tư (PEM)",
      secBearer: "Bearer Token",
      secDbPassword: "Mật khẩu kết nối DB",
      secGeneric: "Giá trị bí mật",

      errTauriOnly: "Ứng dụng cần chạy trong cửa sổ VelCtx (Tauri).",
      errOpenDialogOnly: "Hộp thoại chọn thư mục chỉ khả dụng trong ứng dụng desktop VelCtx.",
      errSaveDialogOnly: "Hộp thoại lưu tệp chỉ khả dụng trong ứng dụng desktop VelCtx.",
      errOpenDialogFail: "Không mở được hộp thoại chọn thư mục: {detail}",
      errScanFail: "Quét thư mục thất bại: {detail}",
      errSecretScanFail: "Quét Secret Guard thất bại: {detail}",
      errCopyFail: "Chép Clipboard thất bại: {detail}",
      errSaveFail: "Lưu tệp thất bại: {detail}",
      errDropFail: "Lỗi xử lý kéo thả: {detail}",
      errDropHookFail: "Không thể đăng ký kéo thả native: {detail}",
      errConfigSaveFail: "Không lưu được cài đặt: {detail}",
      errConfigResetFail: "Không khôi phục được cài đặt: {detail}",

      codeErrClipboardOpen:
        "Không thể mở Clipboard Windows (đang bị ứng dụng khác khóa).",
      codeErrClipboardEmpty: "Không thể xóa nội dung cũ trong Clipboard.",
      codeErrClipboardAlloc: "Không đủ bộ nhớ để sao chép vào Clipboard.",
      codeErrClipboardLock: "Không thể khóa vùng nhớ Clipboard.",
      codeErrClipboardSet: "Không thể ghi dữ liệu vào Clipboard.",
      codeErrFileRead: "Không đọc được tệp: {detail}",
      codeErrFileCreate: "Không thể tạo tệp đầu ra: {detail}",
      codeErrIoWrite: "Lỗi ghi dữ liệu: {detail}",
      codeErrUtf8: "Lỗi mã hóa UTF-8: {detail}",
      codeErrConfigDir: "Không tạo được thư mục cấu hình: {detail}",
      codeErrConfigSerialize: "Lỗi tuần tự hóa cấu hình: {detail}",
      codeErrConfigWrite: "Không ghi được tệp cấu hình: {detail}",
      codeErrConfigAppdata: "Không xác định được biến môi trường APPDATA.",
      codeErrTask: "Lỗi luồng xử lý nền: {detail}",
    },

    en: {
      brandNote: "Clean source bundler for AI",
      authorCredit: "Author: Phạm Ngọc Trí",
      dropOverlayTitle: "Drop folders here to add to VelCtx",
      dropOverlaySub: "Only valid directories will be scanned",

      btnAddFolder: "Add folder",
      btnAddFolderTitle: "Add source folders (Ctrl+O)",
      btnRescan: "Rescan",
      btnRescanTitle: "Rescan source folders (F5)",
      btnClearRoots: "Clear all",
      btnSettings: "Settings",
      btnClose: "Close",
      btnCancel: "Cancel",
      btnSaveApply: "Save & Apply",
      btnResetDefault: "Reset defaults",
      btnCopy: "Copy Clipboard",
      btnCopyTitle: "Copy bundle to Clipboard (Ctrl+Shift+C)",
      btnSave: "Save file...",
      btnSaveTitle: "Save bundle to file (Ctrl+S)",
      btnSelectAll: "Select all",
      btnDeselectAll: "Deselect",
      btnResetFilter: "Clear filter",
      btnUncheck: "Uncheck",

      ariaSourcesList: "Source folders list",
      ariaBrowsePane: "File explorer and skipped files",
      ariaTablist: "File list view modes",
      ariaFileTree: "Source file tree",
      ariaConfigPreview: "Export settings and file preview",
      ariaMetrics: "Current bundle statistics",
      ariaPreviewMode: "File preview view mode",
      ariaLangSwitch: "Switch interface language",
      ariaDismissError: "Dismiss error notice",
      ariaClearFilter: "Clear filter text",
      ariaCompactHelp: "Explain token compaction levels",
      ariaCloseHelp: "Close guide dialog",
      ariaCloseSecret: "Close Secret Guard dialog",
      ariaCloseSettings: "Close settings dialog",
      ariaRemoveSource: "Remove folder {path}",
      ariaExpandDir: "Expand folder {name}",
      ariaCollapseDir: "Collapse folder {name}",
      ariaSelectDir: "Select folder {name}",
      ariaSelectFile: "Select file {path}",
      ariaUncheckFile: "Uncheck file {path}",

      sourcesEmpty:
        'No folders added yet. Click "Add folder" or drag and drop folders directly into this window.',
      presetBadge: "Preset: {label}",

      tabFiles: "Files",
      tabHeavy: "Heaviest",
      tabSkipped: "Skipped",
      filterLabel: "Filter by file name or path",
      filterPlaceholder: "Filter file name or path...",

      treeLoadingTitle: "Scanning folders in background...",
      treeLoadingDesc: "The interface stays responsive while reading the directory tree.",
      treeEmptyInitTitle: "No files to display yet",
      treeEmptyInitDesc: "Add one or more project folders, or drag and drop them into the window.",
      treeEmptyFilterTitle: "No files match your filter",
      treeEmptyFilterDesc: "Try a different search term or clear the current filter.",
      treeEmptyScanTitle: "No matching source files found",
      treeEmptyScanDesc: 'Check the "Skipped" tab or adjust the file size limit / .gitignore option.',

      heavyEmptyTitle: "No files selected yet",
      heavyEmptyDesc:
        "Select files in the Files tab to inspect the Top 15 heaviest files in your bundle.",
      skippedEmptyTitle: "No skipped files",
      skippedEmptyDesc:
        "Sensitive files (.env, config.json), binary assets, or oversized files will appear here with reasons.",

      configFormat: "Export format",
      formatTxt: "TXT (<file path>)",
      formatMd: "Markdown (.md)",
      configCompact: "Token saver",
      compactRaw: "Raw",
      compactBasic: "Basic",
      compactMedium: "Medium",
      compactUltra: "Ultra",
      compactSummaryRaw:
        "Raw (0%): Keeps 100% of original characters, comments, whitespace, and line numbers.",
      compactSummaryBasic:
        "Basic (~10-25%): Trims trailing spaces, collapses blank lines, shortens long base64/SVG strings, keeps 100% of logic.",
      compactSummaryMedium:
        "Medium (~30-50%): Strips normal comments safely, removes blank code lines, tightens {} indentation and JSON, collapses long SQL INSERT runs.",
      compactSummaryUltra:
        "Ultra (~60-85%): Folds long function bodies (>10 lines) and trims the middle of long data/text files (>120 lines), keeping structure and key configs.",
      compactLineNumNote: " (Line numbers apply to the compacted output.)",

      optGitignore: "Respect .gitignore",
      optLineNumbers: "Line numbers",
      optBinaryTree: "Show binary files in tree",
      optSecretGuard: "Enable Secret Guard",
      optMaxKb: "Max KB/file",

      previewDefaultTitle: "File preview",
      previewRaw: "Raw",
      previewCompacted: "Compacted",
      previewEmptyTitle: "No file selected for preview",
      previewEmptyDesc:
        "Click any file name in the left tree to inspect its content before bundling.",
      previewLoadingTitle: "Reading file content...",
      previewErrorTitle: "Unable to read file",
      previewMeta: "{lines} lines, {size}{trunc}",
      previewTruncated: " (preview truncated)",

      metricSelected: "Selected",
      metricSize: "Size",
      metricTokens: "Est. tokens",
      metricFilesCount: "{count} files",
      metricEstimating: "~{raw} (estimating...)",
      metricTokensCompact: "~{raw} -> ~{compacted} tokens ",

      statusScanning: "Scanning folders...",
      statusScanned: "Scanned {files} valid files, {skipped} skipped.",
      statusDuplicateFolder: "That folder is already in the source list.",
      statusDropIgnored:
        "Ignored {count} non-folder items. Please drop source directories.",
      statusSecretScanning: "Scanning selected files for secrets (Secret Guard)...",
      statusSecretFound: "Secret Guard detected {count} potential secret exposures.",
      statusCopying: "Building bundle and copying to Clipboard...",
      statusCopied: "Copied {count} files ({size}){redact} to Clipboard.",
      statusSaving: "Streaming bundle directly to disk...",
      statusSaved: "Saved {count} files ({size}){redact} to {path}",
      statusRedactedTag: " (secrets redacted)",
      statusExcludedAll:
        "Unchecked all files containing secrets; no files remain to export.",
      statusConfigSaved: "Saved settings to %APPDATA%\\VelCtx\\config.json.",
      statusConfigReset: "Restored default settings.",

      dialogOpenFolderTitle: "Select source folders",
      dialogSaveFileTitle: "Save VelCtx bundle",
      dialogConfirmLargeTitle: "Confirm large clipboard copy",
      dialogConfirmLargeBody:
        "Estimated output size is about {size} (above the 5 MB warning threshold). Copying very large payloads to the clipboard can slow down target apps. Continue anyway?",
      dialogConfirmLargeOk: "Copy to Clipboard anyway",

      helpTitle: "Token compaction levels guide",
      helpEstRaw: "0% reduction",
      helpEstBasic: "~10-25% reduction",
      helpEstMedium: "~30-50% reduction",
      helpEstUltra: "~60-85% reduction",
      helpActiveBadge: "Active",
      helpLabelAction: "Main transforms",
      helpLabelTradeoff: "Real trade-offs",
      helpLabelWhen: "When to use",

      helpRawAction:
        "Preserves 100% of original file content without removing characters, comments, or formatting.",
      helpRawTradeoff:
        "No trade-offs; keeps every character and original line number verbatim.",
      helpRawWhen:
        "When you need exact line-by-line edits, diff comparisons, or for small projects.",

      helpBasicAction:
        "Normalizes line endings, strips trailing spaces, collapses blank lines, shortens long base64/SVG strings, and avoids repeating the file list twice.",
      helpBasicTradeoff:
        "No loss of comprehension; only removes redundant whitespace, extra blank lines, and oversized base64/SVG payloads.",
      helpBasicWhen:
        "Recommended daily default for most projects (safe savings with zero semantic loss).",

      helpMediumAction:
        "Includes Basic, strips regular comments via string-aware scanner (keeping URLs, TODO/FIXME, shebangs), drops blank code lines, compacts {} indent and JSON, collapses long SQL INSERT runs while keeping 100% DDL and Python/YAML indent.",
      helpMediumTradeoff:
        "Loses regular explanatory comments, 1:1 original line mapping, and repeated INSERT INTO rows; AI still sees 100% of program logic and DB schema.",
      helpMediumWhen:
        "For medium to large projects when asking AI about execution flow, logic bugs, or code explanations while saving significant tokens.",

      helpUltraAction:
        "Includes Medium, folds function/method bodies longer than 10 lines into skeletons, trims the middle of text/data files over 120 lines, while keeping key configs (package.json, Cargo.toml, tauri.conf.json, *.csproj...) and SQL DDL intact.",
      helpUltraTradeoff:
        "Folds long function bodies (>10 lines) and cuts the middle of long data/text files; AI understands architecture, file links, signatures, and DB schema but not inner details of long functions.",
      helpUltraWhen:
        "For very large projects exceeding context limits to give AI a full architectural map first, or to locate target files before exporting those few files in Basic/Raw mode.",

      helpTipLabel: "Pro tip:",
      helpTipBody:
        "For large codebases, export the whole project in Ultra mode so AI maps the architecture and identifies relevant files, then select only those few target files and export them in Basic or Raw mode for deep edits.",

      secretTitle: "Secret Guard: Sensitive data detected",
      secretIntro:
        "Detected {findings} potential secret matches across {files} selected files. Choose how to proceed:",
      secretFootnote:
        "Original source files on disk are never modified; VelCtx only processes the exported or copied stream.",
      secretBtnExclude: "Exclude these files & Continue",
      secretBtnRedact: "Auto-redact ([REDACTED]) & Continue",
      secretLocTitle: "{path} (Line {line})",

      settingsTitle: "Settings & Filter Presets",
      settingsLangLabel: "Interface language",
      settingsLangVi: "Tiếng Việt (VN)",
      settingsLangEn: "English (EN)",
      settingsPresetLabel: "Language filter preset",
      settingsExtraDirsLabel: "Extra excluded folders (comma-separated)",
      settingsExtraExtsLabel: "Extra file extensions (comma-separated)",
      settingsFootnote:
        "Settings and main options are automatically saved to %APPDATA%\\VelCtx\\config.json.",

      presetAllLabel: "All (Default)",
      presetAllDesc: "Includes all standard VelCtx source and config extensions.",
      presetWebLabel: "Web (HTML/CSS/JS/PHP)",
      presetWebDesc:
        "Prioritizes: .html, .css, .scss, .js, .ts, .php, .sql, .json, .md, .htaccess",
      presetAspnetLabel: "ASP.NET / C#",
      presetAspnetDesc:
        "Prioritizes: .cs, .aspx, .ascx, .master, .cshtml, .csproj, .sln, .sql, .js, .css, .json",
      presetRustLabel: "Rust / Tauri",
      presetRustDesc: "Prioritizes: .rs, .toml, .html, .css, .js, .json, .md",
      presetFlutterLabel: "Flutter / Dart",
      presetFlutterDesc: "Prioritizes: .dart, .yaml, .yml, .json, .gradle, .md",

      skipSensitive: "Sensitive",
      skipBinary: "Binary",
      skipUnreadable: "Unreadable (permission error)",
      skipTooLarge: "Exceeds limit ({actualKb} KB > {limitKb} KB)",

      secGoogleKey: "Google API Key",
      secAqKey: "AQ API Key",
      secCloudflare: "Cloudflare Token",
      secGithub: "GitHub Token",
      secGithubPat: "GitHub PAT",
      secApiKey: "API Secret Key",
      secSlack: "Slack Token",
      secPrivateKey: "Private Key (PEM)",
      secBearer: "Bearer Token",
      secDbPassword: "DB Password",
      secGeneric: "Secret Value",

      errTauriOnly: "This app must run inside the VelCtx desktop window (Tauri).",
      errOpenDialogOnly: "Folder picker dialog is only available in the VelCtx desktop app.",
      errSaveDialogOnly: "Save file dialog is only available in the VelCtx desktop app.",
      errOpenDialogFail: "Failed to open folder picker: {detail}",
      errScanFail: "Folder scan failed: {detail}",
      errSecretScanFail: "Secret Guard scan failed: {detail}",
      errCopyFail: "Failed to copy to Clipboard: {detail}",
      errSaveFail: "Failed to save file: {detail}",
      errDropFail: "Failed to process dropped items: {detail}",
      errDropHookFail: "Could not register native drag and drop: {detail}",
      errConfigSaveFail: "Failed to save settings: {detail}",
      errConfigResetFail: "Failed to reset settings: {detail}",

      codeErrClipboardOpen:
        "Could not open Windows Clipboard (currently locked by another app).",
      codeErrClipboardEmpty: "Could not clear previous Clipboard contents.",
      codeErrClipboardAlloc: "Not enough memory to copy into Clipboard.",
      codeErrClipboardLock: "Could not lock Clipboard memory handle.",
      codeErrClipboardSet: "Could not write data to Clipboard.",
      codeErrFileRead: "Unable to read file: {detail}",
      codeErrFileCreate: "Unable to create output file: {detail}",
      codeErrIoWrite: "I/O write error: {detail}",
      codeErrUtf8: "UTF-8 encoding error: {detail}",
      codeErrConfigDir: "Unable to create config directory: {detail}",
      codeErrConfigSerialize: "Failed to serialize config: {detail}",
      codeErrConfigWrite: "Unable to write config file: {detail}",
      codeErrConfigAppdata: "APPDATA environment variable is unavailable.",
      codeErrTask: "Background task error: {detail}",
    },
  };

  const SECRET_TYPE_KEYS = {
    GOOGLE_API_KEY: "secGoogleKey",
    AQ_API_KEY: "secAqKey",
    CLOUDFLARE_TOKEN: "secCloudflare",
    GITHUB_TOKEN: "secGithub",
    GITHUB_PAT: "secGithubPat",
    API_SECRET_KEY: "secApiKey",
    SLACK_TOKEN: "secSlack",
    PRIVATE_KEY: "secPrivateKey",
    BEARER_TOKEN: "secBearer",
    DB_PASSWORD: "secDbPassword",
    SECRET_VALUE: "secGeneric",
  };

  function normalizeLang(raw) {
    return typeof raw === "string" && raw.trim().toLowerCase() === "en" ? "en" : "vi";
  }

  function getCachedLang() {
    try {
      if (typeof localStorage !== "undefined") {
        return normalizeLang(localStorage.getItem(STORAGE_KEY));
      }
    } catch (_err) {
      // Ignore storage restrictions
    }
    return "vi";
  }

  let currentLang = getCachedLang();

  function setLang(lang, persistCache = true) {
    currentLang = normalizeLang(lang);
    if (typeof document !== "undefined" && document.documentElement) {
      document.documentElement.lang = currentLang;
    }
    if (persistCache) {
      try {
        if (typeof localStorage !== "undefined") {
          localStorage.setItem(STORAGE_KEY, currentLang);
        }
      } catch (_err) {
        // Ignore storage restrictions
      }
    }
    return currentLang;
  }

  function getLang() {
    return currentLang;
  }

  function t(key, params) {
    const dict = DICTS[currentLang] || DICTS.vi;
    let template = Object.prototype.hasOwnProperty.call(dict, key)
      ? dict[key]
      : Object.prototype.hasOwnProperty.call(DICTS.vi, key)
        ? DICTS.vi[key]
        : key;

    if (params && typeof params === "object") {
      template = template.replace(/\{(\w+)\}/g, (_m, k) =>
        Object.prototype.hasOwnProperty.call(params, k) ? String(params[k]) : `{${k}}`
      );
    }
    return template;
  }

  function formatNumber(n) {
    const locale = currentLang === "en" ? "en-US" : "vi-VN";
    return Number(n || 0).toLocaleString(locale);
  }

  function formatBytes(bytes) {
    const val = Number(bytes || 0);
    if (val < 1024) return `${formatNumber(val)} B`;
    if (val < 1024 * 1024) {
      const kb = (val / 1024).toFixed(1);
      return `${kb} KB`;
    }
    return `${(val / (1024 * 1024)).toFixed(2)} MB`;
  }

  function formatSkipReason(item) {
    if (!item) return "";
    switch (item.kind) {
      case "sensitive":
        return t("skipSensitive");
      case "binary":
        return t("skipBinary");
      case "unreadable":
        return t("skipUnreadable");
      case "tooLarge": {
        const actualKb = Math.ceil((item.sizeBytes || 0) / 1024);
        const limitKb = item.limitKb != null ? item.limitKb : "";
        return t("skipTooLarge", {
          actualKb: formatNumber(actualKb),
          limitKb: formatNumber(limitKb),
        });
      }
      default:
        return item.reason || "";
    }
  }

  function formatSecretType(code) {
    const key = SECRET_TYPE_KEYS[code];
    return key ? t(key) : String(code || "");
  }

  function formatBackendError(err) {
    const raw = err instanceof Error ? err.message : String(err || "");
    const exactMap = {
      ERR_CLIPBOARD_OPEN: "codeErrClipboardOpen",
      ERR_CLIPBOARD_EMPTY: "codeErrClipboardEmpty",
      ERR_CLIPBOARD_ALLOC: "codeErrClipboardAlloc",
      ERR_CLIPBOARD_LOCK: "codeErrClipboardLock",
      ERR_CLIPBOARD_SET: "codeErrClipboardSet",
      ERR_CONFIG_APPDATA: "codeErrConfigAppdata",
    };
    if (exactMap[raw]) return t(exactMap[raw]);

    const colonIdx = raw.indexOf(":");
    if (colonIdx > 0) {
      const code = raw.slice(0, colonIdx).trim();
      const detail = raw.slice(colonIdx + 1).trim();
      const prefixMap = {
        ERR_FILE_READ: "codeErrFileRead",
        ERR_FILE_CREATE: "codeErrFileCreate",
        ERR_IO_WRITE: "codeErrIoWrite",
        ERR_UTF8: "codeErrUtf8",
        ERR_CONFIG_DIR: "codeErrConfigDir",
        ERR_CONFIG_SERIALIZE: "codeErrConfigSerialize",
        ERR_CONFIG_WRITE: "codeErrConfigWrite",
        ERR_TASK_SCAN: "codeErrTask",
        ERR_TASK_SECRETS: "codeErrTask",
        ERR_TASK_PREVIEW: "codeErrTask",
        ERR_TASK_ESTIMATE: "codeErrTask",
        ERR_TASK_EXPORT: "codeErrTask",
        ERR_TASK_CLIPBOARD: "codeErrTask",
        ERR_TASK_DIRS: "codeErrTask",
      };
      if (prefixMap[code]) {
        return t(prefixMap[code], { detail });
      }
    }
    return raw;
  }

  function applyDomTranslations(root = document) {
    if (!root || typeof root.querySelectorAll !== "function") return;
    for (const node of root.querySelectorAll("[data-i18n]")) {
      node.textContent = t(node.dataset.i18n);
    }
    for (const node of root.querySelectorAll("[data-i18n-placeholder]")) {
      node.setAttribute("placeholder", t(node.dataset.i18nPlaceholder));
    }
    for (const node of root.querySelectorAll("[data-i18n-title]")) {
      node.setAttribute("title", t(node.dataset.i18nTitle));
    }
    for (const node of root.querySelectorAll("[data-i18n-aria]")) {
      node.setAttribute("aria-label", t(node.dataset.i18nAria));
    }
  }

  const api = {
    DICTS,
    normalizeLang,
    getCachedLang,
    setLang,
    getLang,
    t,
    formatNumber,
    formatBytes,
    formatSkipReason,
    formatSecretType,
    formatBackendError,
    applyDomTranslations,
  };

  if (typeof window !== "undefined") {
    window.VelCtxI18n = api;
  }
  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  }
})();
