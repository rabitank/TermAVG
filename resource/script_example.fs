#
// bg.set "resource/bg_classroom.png"
bg.set ""
chapter.show_title "X-1" 1.0
chapter.show_sub_title "所有人的具体生活，已经降级为思辨性世界的生活。" 1.0

#
layer_heart = layer "LAYER_HEART" "effect" 1005 "heart_beat"
layer_heart.show
text "我喜欢故事" "??" 

#
text "倒不如说没有人不喜欢故事吧" 300

#
layer_heart.hide
layer_error = layer "LayerError" "effect" 1001 "Error"
layer_error.show 1.0
text "从世界发明了故事开始,人类就能通过阅读了解别人浓缩的人生以打法自己平庸的时间."

#
text "理论著作可能是对方花了一生总结的思考, 小说里的冒险者能让读者能在另一个精彩有趣的世界体验一辈子都没办法遇见的刺激经历" "??"

#
text "再蹩脚的创作家,无论是何种载体.在看的时候都是用自己的一部分空洞的时间和别人的思考和点子在交换吧"

#
layer_error.hide 1.0
text "我偏好剧情作品, 阅读了故事就好像多活了几年一样,真是奇妙啊"

#
text "
    █████╗ ██████╗ ██╗   ██╗███████╗███████╗
   ██╔══██╗██╔══██╗╚██╗ ██╔╝██╔════╝██╔════╝
   ███████║██████╔╝ ╚████╔╝ ███████╗███████╗
   ██╔══██║██╔══██╗  ╚██╔╝  ╚════██║╚════██║
   ██║  ██║██████╔╝   ██║   ███████║███████║
   ╚═╝  ╚═╝╚═════╝    ╚═╝   ╚══════╝╚══════╝" 1000
#
text "爱看网文,动漫,古典小说也来着不拒"

#
text "也许这么说有些夸张了,因为阅读终究只是大脑通过文字在幻想嘛,如果是漫画或者视频,还会用上眼睛,耳朵"

#
text "但是没关系,科技在进步,表现和体验故事的方法越来越多.最终会用上鼻子,皮肤,神经和激素.故事越来越拟真和精彩,我们的人生也会因此更加多彩"

#
text "可是还有一个问题.阅读故事的人始终知道自己在阅读故事"

#
text "只要还记得这一点,无论怎样的感官刺激都会变得平淡吧.漫画里主角找到真爱的时候自己虽然感动,但是不会像主角那样幸福,肯定不会和剧中人物一样的心情的."

#
text "没有人会像害怕死一样害怕在游戏里被击杀.幻象不因为幻象表现得很有真实感就不是幻想了,因此有的人也会对故事无感,他们骗不过自己,觉得阅读故事是很平淡体验"

#
fc = character "resource/fc.chr" // 女主 夏界
mc = character "resource/mc.chr" // 主角 艾可思
bxy = character "resource/bxy.chr" // 副女主 白循衍
character_ls.set_characters fc
bg.set "resource/bg_classroom.png"
bgm.set "resource/bgm/relax.mp3"

#
once fc.face however
fc.say 你喜欢我们课代表吗?

#
once mc.face oops
mc.say 喔?啊,不是?欸?

#
layer_glitch = layer "LAYER_GLIYCH" "effect" 1005 "glitch"
layer_glitch.show
fc.say 难道是无意识盯着课代表看?

#
bg.trans_to "resource/bg_c2.png" 1.0

#
set layer_glitch.z_deep 5001

layer_bytestream = layer "LAYER_STREAM" "effect" 1005 "bytestream"
layer_bytestream.show
frame.hide
paragraph.show
paragraph.new "
    啊是没想起来吗那我先来几句吧哎哟我滴妈小白手套AUV好胖好可爱哈基米莫那买路多阿西噶哈压库哪路胖宝宝胖宝宝胖宝宝胖宝宝胖宝宝哈基米哈基米哈基米哈基米哈基米哎哟我滴妈好胖好可爱~
"

#
paragraph.print "
    以上~,你以前在群聊里说可以用这种歌词对暗号来着虽然别人都骂你沙比来的
"

#
layer_glitch.hide
paragraph.print "
    啊还有哦虽然你发了很多哈基米音乐但是我更喜欢偶尔发的音mad鬼畜最喜欢创价和homo了感觉非常有品啊其次就是潮汕英豪传了作为杀马特鬼畜领域的代表性作品也是非常本土化和有创造力呢。

    二次元的话我很喜欢你发的歪弟日报和干长江杂谈时代感正好而且非常有梗可惜这两个都是时代眼泪只能多刷几遍旧视频顺便看看新科动漫的轮播节目还有总是给我发一些幸运星的何意味二创视频希望学长分享之前也要考虑一下别人的审美趣味哈哈。
    
    但是你分享的东方音乐和中v歌曲我也都有听哦每次发的音乐就非常正经呢不过剩下的就全是哈基米哈哈哈完全听不懂只觉得奇异搞笑。还有能不能不要老是发嘲笑O神孝子的视频啊一点也不好笑我也是玩O神的希望学长就算再怎么糖也不要上升到整个游戏玩家啊。
    
    话说你在听吗认真听我放空大脑说的胡话的你也真是神人了。
"

#
paragraph.hide
frame.show
text 这家伙在说什么呢,感觉是玩O玩的所以不敢在网络说话在线下找到我疯狂吐槽顺便高歌一首哈基米音乐

#
bg.set ""
text ""

#
text "左转!"


