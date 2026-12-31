# patch.py <classes>: a throwaway: the runtime records the lines of the generated classes which an exception leaves
import sys,re,os
d=sys.argv[1]; p=d+'/Cobol.java'; s=open(p).read()
LEFT='''
    /** Trial. */
    static final class Left {
        static final String FILE = System.getProperty("cobaltite.left");
        static final java.util.Set<String> SEEN = new java.util.LinkedHashSet<>();
        static String how = "running"; static boolean isOwn; static Thread first;
        static void start() {
            if (FILE == null) return;
            first = Thread.currentThread();
            String[] main = new String[1];
            StackWalker.getInstance(StackWalker.Option.RETAIN_CLASS_REFERENCE).forEach(f -> { if (f.getMethodName().equals("main")) { try { f.getDeclaringClass().getDeclaredField("COBOL_LINES"); main[0] = f.getClassName(); } catch (NoSuchFieldException e) { main[0] = null; } } });
            isOwn = main[0] != null;
            Thread.setDefaultUncaughtExceptionHandler((t, e) -> { of(e); how = "error"; System.err.print("Exception in thread \\"" + t.getName() + "\\" "); e.printStackTrace(); });
            Runtime.getRuntime().addShutdownHook(new Thread(Left::write));
        }
        static synchronized void add(String file, int line) { if (file != null && line > 0) SEEN.add(file + ":" + line); }
        static void here() {
            if (FILE == null) return;
            StackWalker.getInstance().forEach(f -> add(f.getFileName(), f.getLineNumber()));
        }
        static boolean isCut;
        static void of(Throwable e) {
            if (FILE == null) return;
            for (Throwable t = e; t != null; t = t.getCause()) {
                StackTraceElement[] all = t.getStackTrace();
                isCut |= all.length >= 1024;
                for (StackTraceElement f : all) add(f.getFileName(), f.getLineNumber());
            }
        }
        static void write() {
            boolean runs = false;
            for (var one : Thread.getAllStackTraces().entrySet()) {
                boolean isCobol = false, exits = false;
                for (StackTraceElement f : one.getValue()) { isCobol |= f.getClassName().equals("Cobol") || new java.io.File("classes/" + f.getFileName()).exists(); exits |= f.getMethodName().equals("exit") && f.getClassName().startsWith("java.lang."); }
                if (isCobol && one.getKey() != Thread.currentThread()) { if (exits) { for (StackTraceElement f : one.getValue()) add(f.getFileName(), f.getLineNumber()); } else runs = true; }
            }
            String session = "-";
            try { Object agent = Class.forName("org.jacoco.agent.rt.RT").getMethod("getAgent").invoke(null); session = (String) agent.getClass().getMethod("getSessionId").invoke(agent); } catch (ReflectiveOperationException | RuntimeException e) { session = "? " + e; }
            StringBuilder out = new StringBuilder("run " + session + " " + (runs ? "running" : isCut ? "cut" : isOwn ? "whole" : "other-main") + "\\n");
            SEEN.stream().filter(l -> !l.startsWith("Cobol") && new java.io.File("classes/" + l.split(":")[0]).exists()).forEach(l -> out.append(l).append("\\n"));
            try { java.nio.file.Files.writeString(java.nio.file.Path.of(FILE), out, java.nio.file.StandardOpenOption.CREATE, java.nio.file.StandardOpenOption.APPEND); } catch (java.io.IOException e) { System.err.println(e); }
        }
    }
    static { Left.start(); }
'''
s=s.replace("    private Cobol() {\n    }\n","    private Cobol() {\n    }\n"+LEFT,1)
for a in ('super("STOP RUN", null, false, false);','super("GOBACK", null, false, false);','super("PERFORM", null, false, false);','super("the end of another PERFORM", null, false, false);'):
    assert s.count(a)==1,a; s=s.replace(a,a+' Left.here();')
a='    static void failed(RuntimeException e) {\n'; assert s.count(a)==1; s=s.replace(a,a+'        Left.of(e);\n')
a='                end[0] = e;\n'; assert s.count(a)==1; s=s.replace(a,a+'                Left.of(e);\n')
open(p,'w').write(s)
