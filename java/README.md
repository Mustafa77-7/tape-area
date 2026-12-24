# tape-area for Java

```java
import io.github.mustafa77_7.tapearea.Area;
import io.github.mustafa77_7.tapearea.Length;

Length.parse("12' 6 1/2\"").inches();                  // 150.5
Area.parse("14' 6\" x 11' 3\"").squareFeet();          // 163.125
```

Java 11 or newer, no dependencies. Text that cannot be read throws `ParseException`.
