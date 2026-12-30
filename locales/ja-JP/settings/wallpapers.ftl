settings-wallpapers-displays-desc = 各画面の表示内容と配置。
settings-wallpapers-play = 壁紙の再生
settings-wallpapers-play-desc = エンジン、描画レイヤー、シーン。
settings-wallpapers-transitions-desc = 壁紙が次へ切り替わる方法。
settings-wallpapers-awww-desc = awww が画像に使うトランジション。
settings-wallpapers-sound = サウンド
settings-wallpapers-sound-desc = 音量と、壁紙音声を控えるタイミング。
settings-wallpapers-pause-desc = ルールで動く壁紙を一時停止。
settings-wallpapers-plasma = Plasma ロック画面
settings-wallpapers-plasma-desc = ロック時に Plasma が出す壁紙。
settings-wallpapers-niri = Niri オーバービュー
settings-wallpapers-niri-desc = niri のオーバービュー背景。
settings-wallpapers-display-more = その他
settings-wallpapers-lock = { $name } をロック
settings-wallpapers-lock-only = ロックしたディスプレイはマルチピッカーでのみ変わります。
settings-wallpapers-layer-background = 背景
settings-wallpapers-gpu-hint = 自動に戻ります
settings-wallpapers-timeout-hint = 非常に大きな画像向け
settings-wallpapers-animated = 動く壁紙
settings-wallpapers-scenes = シーン
settings-wallpapers-scenes-hint = FPS 上限 · スケーリング
settings-wallpapers-particles-hint = シーンのみ
settings-wallpapers-preview-hint = フレームレート
settings-wallpapers-primary-blank = 最初に使えるもの
settings-wallpapers-colours-every-hint = 各トランジションは、ランダムやカードへの固定で選ばれた場合も含め、再生されるたびにこの色を使います。
settings-wallpapers-colour-slot = { $transition }：{ $slot }
settings-wallpapers-colours-unfollowed = テーマの色がまだないため、元の色で再生します
settings-wallpapers-wave = 波
settings-wallpapers-wave-hint = 幅 × 高さ
settings-wallpapers-position-hint = center、top-left、0.5,0.5 など
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = awww の既定
settings-wallpapers-invert-hint = 原点の Y 軸を反転
settings-wallpapers-preparing = 準備
settings-wallpapers-prepare = 準備
settings-wallpapers-pack-blank = まだなし
settings-wallpapers-drawing-blocked = ドローイングは使えません。先に処理ファイルを選んでください。
settings-wallpapers-volume = 音量
settings-wallpapers-other-apps = 他のアプリ
settings-wallpapers-pause-apps = 一覧のアプリの実行中は一時停止します。
settings-wallpapers-pause-none = 一時停止ルールはオフです。
settings-wallpapers-process-hint = * と ? が使えます
settings-wallpapers-process-action = 選択
settings-wallpapers-process-blank = まだなし
settings-wallpapers-resume-hint = 最後のルールが解除された後
settings-wallpapers-scope-all = すべての画面
settings-wallpapers-scope-display = ウィンドウの画面
settings-wallpapers-rule-fullscreen = 全画面表示
settings-wallpapers-rule-maximised = 最大化
settings-wallpapers-rule-focused = フォーカス中
settings-wallpapers-rule-full-width = 全幅カラム
settings-wallpapers-plasma-left = Plasma に任せます
settings-wallpapers-plasma-static = 固定画像を表示します
settings-wallpapers-plasma-follow = 最後に適用した壁紙に従います
settings-wallpapers-plasma-off-row = 管理なしでは Plasma に触れません。
settings-wallpapers-image-hint = 絶対パス、または ~/ で始まるパス
settings-wallpapers-image-blank = 画像なし
settings-wallpapers-dynamic-hint = ポスターフレームは無音の 1 枚です
settings-wallpapers-niri-off = オフ。オーバービューは niri の背景のままです。
settings-wallpapers-source = ソース
settings-wallpapers-look = 見た目
settings-wallpapers-source-blank = 最後の壁紙
settings-wallpapers-blur = 背景をぼかす
settings-wallpapers-radii = ぼかし半径
settings-wallpapers-radii-hint = 画像 · 動画 · シーン
settings-wallpapers-dim-hint = 0 なし、100 黒
settings-wallpapers-transitions-off = オフ。カードでトランジションを指定していない限り、壁紙はそのまま次へ切り替わります。
settings-wallpapers-transitions-off-foot = トランジションをオンにすると、プレビュー、モニター、砂の画質を選べます。
settings-wallpapers-awww-none = 画像は { $type } で切り替わります。
settings-wallpapers-awww-no-type = トランジションなし
settings-wallpapers-sound-muted = 壁紙の音声はミュートです。
settings-wallpapers-displays-say = { $state ->
        [none] ロック中の画面なし。
        [one] { $names } はロック中。
        [some] { $names } はロック中。
       *[detecting] 画面を検出中。
    }専用の配置がない画面は { $fill }。
settings-wallpapers-play-say = 画像は { $backend }、動画は { $val }Vulkan{ $end }、{ $layer } レイヤー。
settings-wallpapers-awww-say = 画像は { $type }、{ $filter } フィルター、{ $duration } で再生。
settings-wallpapers-sound-say = 壁紙の音声は { $volume } で再生{ $duck ->
        [yes] { "" }、他のアプリの音で一時停止します。
       *[no] します。
    }
settings-wallpapers-pause-say = { $rules }で停止 ({ $scope }){ $apps ->
        [yes] 、一覧のアプリでも。
       *[no] 。
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] このコンポジターはルールに必要なウィンドウの状態の一部を通知しないため、一部のルールでは壁紙を一時停止できません。
       *[all] このコンポジターはウィンドウの状態を通知しないため、ウィンドウのルールでは壁紙を一時停止できません。
    }{ $apps ->
        [yes] 一覧のアプリによる一時停止は引き続き機能します。
       *[no] 実行中のアプリによる一時停止は使えますが、オフになっています。
    }
settings-wallpapers-pause-rules = ルール { $count } 件
settings-wallpapers-plasma-say = { $state ->
        [off] ロック画面は { $mode }。
        [static] ロック画面は { $mode }: { $image }。
       *[follow] ロック画面は { $mode }。シーンは{ $scenes ->
        [live] ライブ描画です。
       *[poster] ポスターフレームです。
    }
    }
settings-wallpapers-niri-say = 表示: { $source ->
       *[current] 現在の壁紙
        [own] 専用のソース
        [stationary] 固定の壁紙
    }{ $blur ->
        [yes] 、ぼかし
       *[no] { "" }
    }、減光 { $dim }{ $auto ->
        [yes] 、再配色
       *[no] { "" }
    }。
settings-wallpapers-device-hint = 自動は CUDA、WebGPU、プロセッサーの順に試します
settings-wallpapers-pack-gpu = グラフィックカードが必要
settings-wallpapers-pack-light = 軽量ファイル、どこでも動作
settings-wallpapers-device-gpu-hint = 自動は CUDA、WebGPU の順に試します
settings-wallpapers-device-cpu-hint = メモリ消費を承認済みです。グラフィックカードが見つかれば自動はそれを使います
settings-wallpapers-no-gpu-say = 壁紙は準備されていません。この処理ファイルを実行できるグラフィックカードがありません。
settings-wallpapers-no-gpu-found = CUDA と WebGPU で使えるデバイスが見つかりません。
settings-wallpapers-no-gpu-choose = 下の 2 つの方法から選んでください。
settings-wallpapers-no-gpu-title = このファイルで壁紙を準備できるグラフィックカードがありません
settings-wallpapers-processor = プロセッサーを使う
settings-wallpapers-processor-hint = 結果は同じです。壁紙 1 枚あたり最大 { $memory } GB の空きメモリと最大 { $seconds } 秒かかります。
settings-wallpapers-light = 軽量な処理ファイル
settings-wallpapers-light-hint = skwd-drawing-model-light をインストールします。被写体の輪郭は粗くなり、メモリは最大 { $memory } GB です。
settings-wallpapers-light-installed = インストール済みの skwd-drawing-model-light に切り替え、それで壁紙を準備します。被写体の輪郭は粗くなり、メモリは最大 { $memory } GB です。
settings-wallpapers-files-desc = 壁紙を準備するモデル、その実行場所、使えるメモリ量です。
settings-wallpapers-preparing-say = 準備する対象: { $scope }, { $battery ->
        [yes] バッテリーでも実行
       *[no] バッテリーでは実行しない
    }; { $auto ->
        [yes] 新しい壁紙は自動で準備します。
       *[no] 新しい壁紙は準備するまで待機します。
    }
settings-wallpapers-scope-selected-phrase = 選択中の壁紙
settings-wallpapers-scope-view-phrase = 現在のビューの壁紙
settings-wallpapers-processor-ask = プロセッサーで準備しますか？
settings-wallpapers-processor-cost = 壁紙 1 枚の準備中に最大 { $memory } GB のメモリと最大 { $seconds } 秒を使います。メモリが足りなくなると、ほかのプログラムが遅くなったり終了したりすることがあります。いつでも元に戻せます。
settings-wallpapers-processor-cancel = キャンセル
settings-wallpapers-slow-say = 処理ファイルに問題はありませんが、このプロセッサーでは確認に { $seconds } 秒以上かかりました。
settings-wallpapers-slow-memory = 考えられる原因: この確認に使える空きメモリは { $free } GB しかありませんでした。プロセッサーでは約 { $needed } GB が必要です。
settings-wallpapers-slow-cores = 考えられる原因: このプロセッサーのコアは { $cores } 個です。時間内に終えるには { $minimum } 個以上のコアが必要です。
settings-wallpapers-slow-unknown = このコンピューターで測定した値からは原因を特定できません。
settings-wallpapers-slow-memory-fix = グラフィックカードがあればそれを使ってください。なければほかのプログラムを閉じて、もう一度試してください。
settings-wallpapers-slow-cores-fix = グラフィックカードがあればそれを使ってください。
settings-wallpapers-slow-unknown-fix = グラフィックカードがあればそれを使ってください。なければ、もう一度試すとうまくいく場合があります。
settings-wallpapers-slow-contact = それでも失敗する場合は、Discord で開発者に問い合わせてください: { $link }
settings-wallpapers-preparation = 準備
settings-wallpapers-preparation-desc = 壁紙から作るトランジションのために壁紙を準備します。
settings-wallpapers-preparation-say = { $state ->
        [empty] 準備できる壁紙はまだありません。
        [stale] { $total } 件中 { $ready } 件の壁紙が{ $sides }の準備済みです。モデルの変更により { $stale } 件は準備し直す必要があります。
       *[ready] { $total } 件中 { $ready } 件の壁紙が{ $sides }の準備済みです。
    }
settings-wallpapers-sides-both = ドローイングと被写体優先
settings-wallpapers-sides-drawing = ドローイング
settings-wallpapers-sides-subject-first = 被写体優先
settings-wallpapers-preparation-counting = 準備済みの壁紙を数えています。
settings-wallpapers-preparation-uncounted = 準備済みの壁紙を数えられませんでした。
settings-wallpapers-plan = { $reason ->
        [not_prepared] この壁紙は準備されていないため
        [stale] この壁紙のドローイングは古いため
        [source_unavailable] この壁紙のファイルを読めないため
        [disabled] トランジションがオフのため
       *[other] この壁紙は今 { $wanted } を再生できないため
    }{ $cut ->
        [yes] 、そのまま切り替わります。
       *[no] 、{ $played } を再生します。
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] プレビューでは { $shader } を再生できず、それ以外がなしなので静止します。
       *[no] プレビューでは { $shader } を再生できないため、{ $otherwise } をループします。
    }

settings-wallpapers-preview-prepared = プレビューには準備済みのサンプル画像2枚を使います。
settings-wallpapers-transitions-kept = { $kind ->
        [random] 毎回ランダムな効果。
       *[shader] 効果は { $effect }。
    }
settings-wallpapers-prepare-now = 今すぐ準備
settings-wallpapers-colours-hint = テーマか自分の色
settings-wallpapers-colours-for = { $transition }用
settings-wallpapers-scope-view = 現在のビュー · { $count }
settings-wallpapers-memory-hint = 上限を超えると自動はプロセッサーでやり直します
settings-wallpapers-memory-gpu-hint = 上限を超えると、その壁紙の準備は止まります
settings-wallpapers-memory-integrated = 内蔵グラフィックスでは最大 { $memory } GB の空きメモリが必要です
settings-wallpapers-memory-cpu-hint = プロセッサー用に引き上げ。上限を超えると、その壁紙の準備は止まります
