# 测试样本

测试共用的样本。加了、改了样本，同步改本文件。

- engine-units/：家目录里名为 `ely-engine@.service` 的四种单元（R20.79）：appimage-0.1.16 为 0.1.16 的 AppImage 所写（经 `/usr/bin/env` 起映像），package 与包的相同，hand 为用户自写，hand-env 为用户自写、也经 `/usr/bin/env` 但起的不是 AppImage；AppRun 与 `ely_platform::install::units` 的测试同读，只有 appimage-* 应删
- media/clip.mp4：1 秒 H.264/AAC
- pdf/aes128.pdf：AES-128 加密，打开密码 user、所有者密码 owner
- pdf/sizes.pdf：LibreOffice 26.2 由 Writer 文档导出的 PDF，30 段拉丁与中文（子集 Liberation Serif、Noto Serif CJK）、一张图，存后大小的测试用
- pdf/signer.p12 与 signer.der：自签名测试证书，密码 ely
- pdf/chain-root.der 与 chain-leaf.der：测试用的根与其签发的证书
- pdf/slanted.pdf：Letter 一页，一条转 45° 的高亮（QuadPoints 照规范的交叉序），由同目录 make-slanted.py 生成（#188）
- pdf/srgb.icc：littleCMS 内建的 sRGB ICC 配置文件，由同目录 make-srgb.py 生成
- show/links.fodp：三张幻灯片，文字链接到幻灯片名、网址与不存在的幻灯片，读放映副本里的链接用
- show/sections.pptx：t.pptx 加两个章节（p14:sectionLst），sections-utf16.pptx 同而 presentation.xml 为 UTF-16LE，sections-locked.pptx 为其加密版，打开密码 ely，sections-locked-tail.pptx 同而目录移到文件末尾、`EncryptedPackage` 在最后一格
- show/sections-zip64.pptx：sections.pptx 改写成全部 zip64 记录（目录项的大小与偏移、结尾记录都指向 zip64 字段），由同目录 make-zip64.py 生成
- show/sections-odd-zip64.pptx：sections-zip64.pptx 里演示部件的目录项写出原长真值、压缩长与本地头偏移仍标为 zip64、扩展字段写满三项（内核读得出，按标记依次读者读错），由同目录 make-odd-zip64.py 生成
- show/script-link.pptx：故意的恶意样本（R20.50），t.pptx 第 1 张首个形状的点击链接指向 `vnd.sun.star.script:`，由同目录 make-script-link.py 生成
- tree/launcher-fails、launcher-held、launcher-pwd、launcher-session：ElyTree 终端启动器测试用的可执行脚本（Git 里 100755）
- git/git-2.39、git-2.40：只报版本的假 Git（版本下限测试），git-fails：报出版本后以 7 失败的假 Git
- pdf/stale-worker、crossed-worker：答错盖章与错号的假 PDF worker（皆 Git 里 100755：测试里现写现跑的程序会撞上别的测试 fork 出的子进程而报 ETXTBSY）
- table/kept.xlsx：照 Excel 写法的 XLSX，含 Calc 不认的函数（`CUBEVALUE`、`_xlfn.TRANSLATE`，一组共享公式）与其缓存值，kept-more.xlsx 含布尔、空串、缺值、坏数、数组（含各类成员）与易变函数，kept-more.ods 含属性顺序不同的空串、空串与坏数的矩阵成员，kept-strings.xlsx 含内联与共享字符串的数组成员、坏索引与用未知函数的定义名称，spill.xlsx 含 Excel 的动态数组（`cm` 指向 `xl/metadata.xml` 的 XLDAPR，其一此刻只占一格）、普通数组与块非动态的数组，spill-broken.xlsx 同而 metadata.xml 读不出，spill-empty.xlsx 同而 metadata.xml 为零字节，booleans.xlsx 含公式里裸的 `TRUE`、`FALSE`，date1904.xlsx 为 1904 日期系统（Excel for Mac 的 `date1904`）的序列号、`TEXT` 与 `DATE`，皆由同目录 make-kept.py 生成
- r-macro-demo.fods：R 宏的样本（首尾带空格的文字、前导零的文字、数字、逻辑值、空格与公式），rscript-fails、rscript-held、rscript-invalid：以 7 失败、一直不退、写出越界指令的假 Rscript（Git 里 100755，理由同 git-fails）
- pivot.xlsx：照 Excel 写法的紧凑透视表，无标题属性（Excel 显示 Row Labels、Column Labels、Grand Total），pivot-named.xlsx 同而三个标题属性为中文，pivot-blank.xlsx 行、列标题为空串，pivot-columns.xlsx 只有列字段、标题为中文，pivot-values.xlsx 同而两个值字段按行排（行区只有数据布局字段），pivot-values-named.xlsx 同而 `dataCaption` 为中文（数值），pivot-empty.xlsx 只有列字段而无值字段、旁边 H4 与下方 E5、G5 有用户的值，pivot-name-formula.xlsx、pivot-name-quote.xlsx、pivot-name-number.xlsx 同 pivot-columns.xlsx 而值字段名为 `=1+1`、`'Revenue`、`123`（照 Excel 存的文件），皆由同目录 make-pivot.py 生成
- general.xlsx：照 openpyxl 写法的最小 XLSX，全部单元格为 General（`numFmtId=0`，无 `numFmts`），三行数字与中文文本，由同目录 make-general.py 生成（#144）
- centered.xlsx：照 Excel 写法的最小 XLSX，A1 左右与上下皆居中（`alignment horizontal="center" vertical="center"`），B1 无对齐，由同目录 make-centered.py 生成（#233）
- video-link.xlsx：B1 是指向同目录 `附件/clip.mp4` 的超链接（同 #234 所附样本的写法），由同目录 make-video-link.py 生成；测试把它与 `media/clip.mp4` 照此摆进临时目录
- links.xlsx：两张表的超链接，一个 `location` 自带 `#`（第三方导出工具的写法）、一个不带、一个外部网址，由同目录 make-links.py 生成
- office/backslash.docx、backslash.xlsx：腾讯文档式的反斜杠目录条目，broken.docx：名字含问号的坏包，malformed.docx：正文 XML 截断一半（内核在导入中问是否修复），equation.docx：公式里数学连字符（Word 显示为减号）与一段普通文字的连字符，toc.docx：内容控件里有标题的目录、域结束独占末段，toc-untitled.docx 同而无标题，toc-bare.docx 同而无内容控件（裸目录域），toc-native.fodt：Writer 自建的无标题目录，其后是标题与正文，toc-tail.docx 与 toc-tail-untitled.docx：有、无标题的目录，域结束后同段还有正文，toc-tail-entry.docx 与 toc-tail-entry-untitled.docx 同而域结束在末条目录里、其后同段是正文，toc-shape.docx 与 toc-shape-untitled.docx 同而其后同段只有浮动文本框，toc-inline.docx：目录条目在行内内容控件里，redline.docx：书签、指向它的 PAGEREF 与一处插入一处删除（打开后不得算已修改），includetext.docx：INCLUDETEXT 独占一段（带 `\* MERGEFORMAT`）、同段另有文字、跨两段（带 `\!`）各一处（其源 include.docx 由测试现写），ole-link.docx：Word 写法的链接工作表（LINK 域里 `Type="Link"` 的对象，外部目标 source.xlsx，预览图），ole-link-other.docx 同而为未知种类（`AcroExch.Document.DC`，Ely 只能存成图片），ole-link-other-locked.docx 为其由 Word 加密的版本（打开密码 ely），测试另以 Word 的绝对目标（`file:///C:\...`）现写 ole-link-word.docx，皆由同目录 make-packages.py 生成
- office/alias.ttf：DejaVu Sans 截到 ASCII、改名的字体，家族名英文为 Ely Alias Sans、简体中文为“别名黑体”（DejaVu 的许可要求改过的字体换名），由同目录 make-alias.py 以 DejaVuSans.ttf 生成；Linux 的字体测试把它放进 worker 配置目录的 `user/fonts`
- ui/gap.ttf：alias.ttf 加一个 em 的行距（hhea 与 typo 的 lineGap，去掉 USE_TYPO_METRICS），改名 Ely Gap Sans，由同目录 make-gap.py 生成；`crates/ely-ui/tests/line_gap.rs` 用它核对一行的上下伸部不含行距
- office/word.docx：Gitea #9 的 Word EQ 域（分数、根号、`\SU`、`\CO2`、读不通的域、`\s\do` 带与不带降低量、两个带 Word 缓存结果的域）与随所在运行降低的图片，手写
- office/list-indent.docx：照 #184 附件的编号：段落样式首行缩进两字符（`firstLineChars="200" firstLine="420"`），列表第一级 425/425、第二级 567/567，10.5 磅，兼容模式 15、默认制表位 420；各项文字皆为“Item”，依次为 Alpha、Beta、Zero、Bare、Styled、Body、Ruled（经样式 ListRight 编号，基样式带右缩进与首行缩进 420）；Alpha 照附件 1.2 带 `left=569 hangingChars=270 hanging=569`，其余只有 `firstLineChars="0"`：Beta 第二级、Zero 第一级、Bare 只给 numId、Styled 级别取自样式、Body 级别 9（不编号），由同目录 make-list-indent.py 生成（#184）
- office/char-indent.docx：#202 的按字符缩进：默认 12 磅，文字 17 磅；第一段首行缩进两字符（`firstLineChars="200" firstLine="680"`，两行长），第二段左缩进两字符（`leftChars="200" left="680"`），第三段左缩进四字符加悬挂两字符（`leftChars="400" hangingChars="200"`，两行长），第四段无缩进；由同目录 make-char-indent.py 生成（#202）
- office/cover.docx、office/cover.doc：#237 的表单封面，三段 15 磅粗体：第一段左缩进 1680 缇、首行 420 缇，第二段左缩进 1504 缇、首行 1.98 字符（`firstLineChars="198"`），两段标签后跟 24 个带下划线的空格，第三段无缩进；DOCX 带 `ulTrailSpace`；由同目录 make-cover-doc.py 生成，DOC 是 LibreOffice 存的（`sprmPDxaLeft` 加 `sprmPDxcLeft1`，`fDntULTrlSpc` 为 0，与 WPS 写的同式）；cover-zero-first.doc、cover-zero-last.doc 由它把第二段的 `sprmPDxcLeft1`=198 换成 `sprmPDxcLeft`=0，放在 `sprmPDxaLeft`=1504 之前或之后；cover-styled-first.doc、cover-styled-last.doc 同此，但第二段用左缩进两字符的段落样式（`leftChars="200"`），由此换出的是段落的 `sprmPDxcLeft1`=198 加 `sprmPDxcLeft`=200（#237）
- office/list-level.docx：五个编号项，列表第一级 425/425、第二级 567/567；样式级别照 Word 的多级标题写法：样式的 numPr 带 ilvl，级别以 `w:pStyle` 连回样式（第一级连 NumChild，第二级连 Level2），依次：RightFirst（直接第二级，样式右缩进 200、首行 200）、StyleLeft（Level2 样式给级别，直接 `w:left=425`）、DirectRight（直接第一级、直接 `w:right=200`）、DirectHanging（直接第二级、直接 `w:hanging=300`）、StyleRight（NumChild 样式给编号，基样式只有右缩进 200）、DeepRight 与 DeepPlain（Leaf 样式，经 Mid 继承带编号与左 900、首行 200 的 NumBase；前者另有直接右缩进 200）、AboveList（Leaf2 样式，编号在 NumMid，左 900、首行 200 在其上的 Top）、LongRight（Chain0 起 66 层样式链到 NumBase，直接右缩进 200）、TableRight（表格样式 Indented 左 900、悬挂 200、左 300 字符、悬挂 100 字符，格内段落 NumChild 样式编号、直接右缩进 200），表格后一个空段落；NumBase 与 NumMid 各用自己的列表（第一级 425/425，`w:pStyle` 连回各自样式）；文字皆为“Item”，由同目录 make-list-level.py 生成（R27.95）
- office/eq-cached-picture.docx：一个 EQ 分数域，separate 之后是 Word 缓存的图片（red.png），手写
- office/eq-cached-kinds.docx：十二个 EQ 分数域，separate 之后各是一种 Word 缓存：嵌套的 PAGE、QUOTE 域，DrawingML 文本框与形状，VML 文本框与图片，OMML，换行与制表，链接的 OLE 对象，带范围的批注，脚注与尾注引用；末段另引一个真脚注、一个真尾注；由同目录 make-packages.py 生成
- show/video.pptx：1 秒的 clip.mp4、其淡入与点击即播放暂停的触发序列（PowerPoint 的写法），由同目录 make-media.py 生成
- epub/sample.epub：两章、目录、中文与一张缺失的图片（MuPDF 排版时警告），由同目录 make-sample.py 生成
- mail/sample.eml：带编码主题、分组抄送、纯文本加 HTML、cid 图片与附件的邮件，LF 行尾，测试换成 CRLF
