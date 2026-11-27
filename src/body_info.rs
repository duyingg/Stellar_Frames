/// (Overview, NASA reference). Fictional tracers are described explicitly as such.
pub fn overview(name: &str) -> (&'static str, Option<&'static str>) {
    const PLANETS: Option<&str> = Some("https://science.nasa.gov/solar-system/planets/");
    const JUPITER: Option<&str> = Some("https://science.nasa.gov/jupiter/jupiter-moons/");
    const MARS: Option<&str> = Some("https://science.nasa.gov/mars/moons/");
    match name {
        "太阳" => ("太阳是太阳系的恒星，主要由氢和氦组成。它的引力让行星等天体保持绕行，也是地球主要的光和热来源。", Some("https://science.nasa.gov/sun/facts/")),
        "水星" => ("水星最靠近太阳，也是八大行星中最小的一颗。它是岩质行星，表面遍布撞击坑，没有天然卫星。", PLANETS),
        "金星" => ("金星是距太阳第二近的岩质行星。浓厚的大气使它的表面成为八大行星中最热的。这里的贴图展示雷达重建的地表，而非可见光下的云层。", PLANETS),
        "地球" => ("地球是距太阳第三近的岩质行星。地表大部分被海洋覆盖，月球是它唯一的天然卫星。改变参考原点，可以比较同一段地月运动的不同表现。", PLANETS),
        "火星" => ("火星是距太阳第四近的岩质行星，表面含铁矿物氧化形成的尘埃使它呈红色。它有火卫一和火卫二两颗小卫星。", PLANETS),
        "木星" => ("木星是太阳系中最大的行星，是一颗气态巨行星。明暗云带及大红斑是它显眼的特征。程序中收录了四颗伽利略卫星。", PLANETS),
        "土星" => ("土星是一颗气态巨行星，以明亮的环系闻名。环由众多冰粒和岩石碎片组成；画布中显示的是简化示意。", PLANETS),
        "天王星" => ("天王星是一颗冰巨行星。它的自转轴倾斜很大，从轨道平面看几乎是侧躺着自转。", PLANETS),
        "海王星" => ("海王星是八大行星中距太阳最远的一颗。它是一颗冰巨行星，大气中会出现强风。", PLANETS),
        "月球" => ("月球是地球唯一的天然卫星，表面可辨认许多撞击坑以及较暗的月海。它的自转周期与公转周期基本一致，因此总是大致以同一面朝向地球。", Some("https://science.nasa.gov/moon/")),
        "火卫一" => ("火卫一（Phobos）是火星两颗卫星中较大、也更靠近火星的一颗。它形状不规则，绕火星运动很快。", MARS),
        "火卫二" => ("火卫二（Deimos）是火星两颗卫星中较小的一颗。它距火星更远，因此绕行一周比火卫一用时更长。", MARS),
        "木卫一" => ("木卫一（Io）是四颗伽利略卫星中最靠近木星的一颗，以活跃的火山闻名。", JUPITER),
        "木卫二" => ("木卫二（Europa）表面覆盖着冰壳。观测证据表明，冰壳下可能有全球性的咸水海洋。", JUPITER),
        "木卫三" => ("木卫三（Ganymede）是太阳系中最大的卫星，属于木星的四颗伽利略卫星之一。", JUPITER),
        "木卫四" => ("木卫四（Callisto）是四颗伽利略卫星中距木星最远的一颗，表面保存着大量撞击坑。", JUPITER),
        "哈雷彗星" => ("哈雷彗星（1P/Halley）是一颗周期彗星，平均约 76 年绕太阳一周。它沿狭长的轨道逆行，近日距约 0.59 AU，远日距约 35 AU。画布中的标记代表彗核。", Some("https://science.nasa.gov/solar-system/comets/1p-halley/")),
        "谷神星" => ("谷神星（1 Ceres）是火星与木星之间主小行星带内最大的天体，现归类为矮行星。NASA 的黎明号曾绕它飞行并探测其表面。", Some("https://science.nasa.gov/dwarf-planets/ceres/facts/")),
        "智神星" => ("智神星（2 Pallas）是主小行星带内较大的小行星之一。其轨道相对黄道面倾斜约 35°，在三维视图中可以和行星轨道比较。", Some("https://nssdc.gsfc.nasa.gov/planetary/factsheet/asteroidfact.html")),
        "婚神星" => ("婚神星（3 Juno）是主小行星带内的一颗岩质小行星，其轨道偏心率约 0.25，绕太阳一周约需 4.4 年。", Some("https://nssdc.gsfc.nasa.gov/planetary/factsheet/asteroidfact.html")),
        _ if name.starts_with("示踪星 ") => ("这是一颗虚拟示踪星，用来对比银河场景中不同参考原点下的轨迹。名称和轨道参数均为教学设定，不对应实际观测天体。", None),
        _ => ("这是用于显示模型运动的对象，未收录独立的观测介绍。", None),
    }
}
