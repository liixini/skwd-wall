settings-wallpapers-displays-desc = 每个显示器显示的内容及其放置方式。
settings-wallpapers-play = 壁纸如何播放
settings-wallpapers-play-desc = 引擎、绘制图层和场景。
settings-wallpapers-transitions-desc = 壁纸如何切换到下一张。
settings-wallpapers-awww-desc = awww 用于图片的过渡。
settings-wallpapers-sound = 声音
settings-wallpapers-sound-desc = 音量，以及壁纸音频何时让路。
settings-wallpapers-pause-desc = 满足规则时暂停动态壁纸。
settings-wallpapers-plasma = Plasma 锁屏
settings-wallpapers-plasma-desc = Plasma 锁屏时显示哪张壁纸。
settings-wallpapers-niri = Niri 概览
settings-wallpapers-niri-desc = 在 niri 上显示。概览后方的背景。
settings-wallpapers-display-more = 更多
settings-wallpapers-lock = 锁定 { $name }
settings-wallpapers-lock-only = 锁定的显示器只能通过多选器更改。
settings-wallpapers-layer-background = 背景
settings-wallpapers-gpu-hint = 回退到自动
settings-wallpapers-timeout-hint = 用于超大图片
settings-wallpapers-animated = 动态壁纸
settings-wallpapers-scenes = 场景
settings-wallpapers-scenes-hint = FPS 上限 · 缩放
settings-wallpapers-particles-hint = 仅场景
settings-wallpapers-preview-hint = 帧率
settings-wallpapers-primary-blank = 第一个可用
settings-wallpapers-colours-every-hint = 每个过渡在播放时都会使用这些颜色，包括随机或固定在卡片上时。
settings-wallpapers-colour-slot = { $transition }：{ $slot }
settings-wallpapers-colours-unfollowed = 还没有主题颜色，因此使用原始颜色
settings-wallpapers-wave = 波浪
settings-wallpapers-wave-hint = 宽 × 高
settings-wallpapers-position-hint = center、top-left 或 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = awww 默认
settings-wallpapers-invert-hint = 翻转原点的 Y 轴
settings-wallpapers-preparing = 准备
settings-wallpapers-prepare = 准备
settings-wallpapers-pack-blank = 暂无
settings-wallpapers-drawing-blocked = 绘制不可用。请先选择处理文件。
settings-wallpapers-volume = 音量
settings-wallpapers-other-apps = 其他应用
settings-wallpapers-pause-apps = 列表中的应用运行时暂停。
settings-wallpapers-pause-none = 没有开启暂停规则。
settings-wallpapers-process-hint = 支持 * 和 ?
settings-wallpapers-process-action = 选择
settings-wallpapers-process-blank = 暂无
settings-wallpapers-resume-hint = 最后一条规则解除后
settings-wallpapers-scope-all = 所有显示器
settings-wallpapers-scope-display = 窗口所在显示器
settings-wallpapers-rule-fullscreen = 全屏窗口
settings-wallpapers-rule-maximised = 最大化窗口
settings-wallpapers-rule-focused = 聚焦窗口
settings-wallpapers-rule-full-width = 全宽列
settings-wallpapers-plasma-left = 交给 Plasma
settings-wallpapers-plasma-static = 显示静态图片
settings-wallpapers-plasma-follow = 跟随上次应用的壁纸
settings-wallpapers-plasma-off-row = 不管理时不改动 Plasma。
settings-wallpapers-image-hint = 绝对路径，或以 ~/ 开头
settings-wallpapers-image-blank = 未设置图片
settings-wallpapers-dynamic-hint = 海报帧是一张静音图片
settings-wallpapers-niri-off = 已关闭。概览保留 niri 自己的背景。
settings-wallpapers-source = 来源
settings-wallpapers-look = 外观
settings-wallpapers-source-blank = 上一张壁纸
settings-wallpapers-blur = 模糊背景
settings-wallpapers-radii = 模糊半径
settings-wallpapers-radii-hint = 图片 · 视频 · 场景
settings-wallpapers-dim-hint = 0 无，100 全黑
settings-wallpapers-transitions-off = 已关闭。除非卡片设置了过渡，壁纸会直接切换到下一张。
settings-wallpapers-transitions-off-foot = 开启过渡后可选择预览、显示器和沙粒质量。
settings-wallpapers-awww-none = 图片通过 { $type } 切换。
settings-wallpapers-awww-no-type = 无过渡
settings-wallpapers-sound-muted = 壁纸音频已静音。
settings-wallpapers-displays-say = { $state ->
        [none] 没有锁定的显示器。
        [one] { $names } 已锁定。
        [some] { $names } 已锁定。
       *[detecting] 正在检测显示器。
    }没有单独放置方式的显示器使用 { $fill }。
settings-wallpapers-play-say = 图片用 { $backend }，视频用 { $val }Vulkan{ $end }，位于 { $layer } 图层。
settings-wallpapers-awww-say = 图片播放 { $type }，滤镜 { $filter }，时长 { $duration }。
settings-wallpapers-sound-say = 壁纸音频音量 { $volume }{ $duck ->
        [yes] { "" }，其他应用发声时暂停。
       *[no] 。
    }
settings-wallpapers-pause-say = { $rules } 时在 { $scope } 上暂停{ $apps ->
        [yes] ，列表中的应用也会暂停。
       *[no] 。
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] 此合成器不会报告你的规则所需的全部窗口状态，因此部分规则无法暂停壁纸。
       *[all] 此合成器不报告窗口状态，因此窗口规则无法暂停壁纸。
    }{ $apps ->
        [yes] 列表中的应用仍会暂停壁纸。
       *[no] 按运行中的应用暂停仍然可用，但目前已关闭。
    }
settings-wallpapers-pause-rules = { $count } 条窗口规则
settings-wallpapers-plasma-say = { $state ->
        [off] 锁屏 { $mode }。
        [static] 锁屏 { $mode }: { $image }。
       *[follow] 锁屏 { $mode }，场景为{ $scenes ->
        [live] 实时渲染。
       *[poster] 海报帧。
    }
    }
settings-wallpapers-niri-say = 显示 { $source ->
       *[current] 当前壁纸
        [own] 独立来源
        [stationary] 一张固定壁纸
    }{ $blur ->
        [yes] ，模糊
       *[no] { "" }
    }，调暗 { $dim }{ $auto ->
        [yes] ，重新着色
       *[no] { "" }
    }。
settings-wallpapers-device-hint = 自动依次尝试 CUDA、WebGPU、处理器
settings-wallpapers-pack-gpu = 需要显卡
settings-wallpapers-pack-light = 较轻的文件，到处都能运行
settings-wallpapers-device-gpu-hint = 自动依次尝试 CUDA、WebGPU
settings-wallpapers-device-cpu-hint = 你已确认内存开销。如果出现显卡，自动会使用显卡
settings-wallpapers-no-gpu-say = 壁纸未准备：没有显卡能运行这些处理文件。
settings-wallpapers-no-gpu-found = CUDA 和 WebGPU 未找到可用设备。
settings-wallpapers-no-gpu-choose = 请从下面两种方式中选择一种。
settings-wallpapers-no-gpu-title = 没有显卡能用这些文件准备壁纸
settings-wallpapers-processor = 使用处理器
settings-wallpapers-processor-hint = 效果相同。每张壁纸最多需要 { $memory } GB 可用内存和最多 { $seconds } 秒。
settings-wallpapers-light = 较轻的处理文件
settings-wallpapers-light-hint = 安装 skwd-drawing-model-light。主体轮廓更粗糙，最多 { $memory } GB 内存。
settings-wallpapers-light-installed = 切换到已安装的 skwd-drawing-model-light，并用它准备你的壁纸。主体轮廓更粗糙，最多 { $memory } GB 内存。
settings-wallpapers-files-desc = 准备壁纸的模型、运行位置以及可使用的内存。
settings-wallpapers-preparing-say = 准备 { $scope }, { $battery ->
        [yes] 使用电池时也准备
       *[no] 使用电池时不准备
    }; { $auto ->
        [yes] 新壁纸会自动准备。
       *[no] 新壁纸会等你手动准备。
    }
settings-wallpapers-scope-selected-phrase = 所选壁纸
settings-wallpapers-scope-view-phrase = 当前视图中的壁纸
settings-wallpapers-processor-ask = 在处理器上准备？
settings-wallpapers-processor-cost = 每张壁纸准备时最多占用 { $memory } GB 内存和 { $seconds } 秒。内存不足时，其他程序可能变慢或被关闭。你可以随时切换回来。
settings-wallpapers-processor-cancel = 取消
settings-wallpapers-slow-say = 处理文件没有问题，但这台处理器检查它们用了超过 { $seconds } 秒。
settings-wallpapers-slow-memory = 可能原因：这次检查只有 { $free } GB 可用内存，而它在处理器上大约需要 { $needed } GB。
settings-wallpapers-slow-cores = 可能原因：这台处理器有 { $cores } 个核心，这些文件需要 { $minimum } 个或更多核心才能按时完成。
settings-wallpapers-slow-unknown = 在这台电脑上测得的数据都无法解释原因。
settings-wallpapers-slow-memory-fix = 如果这台电脑有显卡，请使用显卡。否则请关闭其他程序后重试。
settings-wallpapers-slow-cores-fix = 如果这台电脑有显卡，请使用显卡。
settings-wallpapers-slow-unknown-fix = 如果这台电脑有显卡，请使用显卡。否则，重试一次可能会有帮助。
settings-wallpapers-slow-contact = 如果仍然失败，请在 Discord 上联系开发者：{ $link }
settings-wallpapers-preparation = 准备进度
settings-wallpapers-preparation-desc = 为由壁纸本身生成的过渡准备壁纸。
settings-wallpapers-preparation-say = { $state ->
        [empty] 暂时没有可准备的壁纸。
        [stale] { $total } 张壁纸中有 { $ready } 张已为{ $sides }就绪。更换模型后有 { $stale } 张需要重新准备。
       *[ready] { $total } 张壁纸中有 { $ready } 张已为{ $sides }就绪。
    }
settings-wallpapers-sides-both = 绘制和主体优先
settings-wallpapers-sides-drawing = 绘制
settings-wallpapers-sides-subject-first = 主体优先
settings-wallpapers-preparation-counting = 正在统计已准备的壁纸。
settings-wallpapers-preparation-uncounted = 无法统计已准备的壁纸。
settings-wallpapers-plan = { $reason ->
        [not_prepared] 这张壁纸尚未准备
        [stale] 这张壁纸的绘制已过期
        [source_unavailable] 无法读取这张壁纸的文件
        [disabled] 过渡已关闭
       *[other] 这张壁纸现在无法播放 { $wanted }
    }{ $cut ->
        [yes] ，因此直接切换。
       *[no] ，因此播放 { $played }。
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] 预览无法播放 { $shader }，且否则设为无，因此保持静止。
       *[no] 预览无法播放 { $shader }，因此循环播放 { $otherwise }。
    }

settings-wallpapers-preview-prepared = 预览使用两张已准备好的示例图片。
settings-wallpapers-transitions-kept = { $kind ->
        [random] 每次切换使用随机效果。
       *[shader] 切换使用{ $effect }。
    }
settings-wallpapers-prepare-now = 立即准备
settings-wallpapers-colours-hint = 来自主题或自选
settings-wallpapers-colours-for = 用于 { $transition }
settings-wallpapers-scope-view = 当前视图 · { $count }
settings-wallpapers-memory-hint = 超出上限时，自动改用处理器重试
settings-wallpapers-memory-gpu-hint = 超出上限时，该壁纸的准备会停止
settings-wallpapers-memory-integrated = 集成显卡最多需要 { $memory } GB 可用内存
settings-wallpapers-memory-cpu-hint = 已为处理器提高；超出上限时，该壁纸的准备会停止
