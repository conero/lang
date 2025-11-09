/**
 * 头部单元测试
 */

const language = ["C", "C++", "Java", "Python", "JavaScript"];

// componentDidMount → useEffect(() => {}, [])
// componentDidUpdate → useEffect(() => {}, [依赖项])
// componentWillUnmount → useEffect 返回的清理函数

export default function HeaderCell({
  title,
  todoDesc,
  size = 100,
  hiddenTitle = false,
}) {
  //  状态控制
  const [index, setIndex] = React.useState(0);

  // 列表渲染
  const listItems = language.map((person) => <li>{person}</li>);
  // 数组筛选： Array.filter(callback(element, index, array))

  // 首次渲染
  // 模拟 componentDidMount（只执行一次）
  React.useEffect(() => {
    // 组件第一次渲染时执行

    // 模拟 componentWillUnmount（清理函数）
    return () => {
      // 组件销毁时执行
    };
  }, []);

  // 监听数据变化
  // 模拟 componentDidUpdate（状态变化时执行）
  useEffect(() => {
    // 监听数据变化
    console.log("index:", index);
  }, [index]);

  return (
    <>
      {/* 条件渲染 */}
      {hiddenTitle ? <h3>{title}</h3> : null}
      <div>
        <button style={{ width: size }} onClick={() => setIndex(index + 1)}>
          {todoDesc}
        </button>
      </div>

      {/* 列表展示渲染 */}
      <ul>{listItems}</ul>
    </>
  );
}
