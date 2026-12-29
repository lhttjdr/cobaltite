import java.sql.*;
public class J1 {
  static Connection c;
  static String w(SQLWarning w){StringBuilder b=new StringBuilder();for(;w!=null;w=w.getNextWarning())b.append(" [").append(w.getErrorCode()).append(' ').append(w.getSQLState()).append(' ').append(String.valueOf(w.getMessage()).split("\n")[0]).append(']');return b.length()==0?" -":b.toString();}
  static void ex(String t){try(Statement s=c.createStatement()){s.setEscapeProcessing(false);s.execute(t);System.out.println("EXEC "+t.substring(0,Math.min(90,t.length()))+" | stmt"+w(s.getWarnings())+" conn"+w(c.getWarnings()));c.clearWarnings();}catch(SQLException e){System.out.println("EXEC "+t+" | "+e.getErrorCode()+" "+e.getMessage().split("\n")[0]);}}
  static void q(String t,int size){
    System.out.println("CUR size "+size+" "+t);
    try(PreparedStatement s=c.prepareStatement(t)){
      s.setFetchSize(size);
      ResultSet r;
      try{r=s.executeQuery();}catch(SQLException e){System.out.println("  open "+e.getErrorCode()+" "+e.getMessage().split("\n")[0]);return;}
      System.out.println("  open ok stmt"+w(s.getWarnings())+" rs"+w(r.getWarnings()));
      for(int i=1;i<7;i++){
        try{boolean b=r.next();System.out.println("  next "+i+" "+b+(b?" "+r.getString(1):"")+" stmt"+w(s.getWarnings())+" rs"+w(r.getWarnings())+" conn"+w(c.getWarnings()));if(!b)break;}
        catch(SQLException e){System.out.println("  next "+i+" "+e.getErrorCode()+" "+e.getMessage().split("\n")[0]);}
      }
    }catch(SQLException e){System.out.println("  "+e.getErrorCode()+" "+e.getMessage().split("\n")[0]);}
  }
  public static void main(String[] a)throws Exception{
    c=DriverManager.getConnection("jdbc:oracle:thin:@//localhost:1521/FREEPDB1","T0911","T0911");c.setAutoCommit(false);
    for(int n:new int[]{1,2,10}){q("SELECT 10/(LEVEL-1) FROM DUAL CONNECT BY LEVEL<5",n);q("SELECT 10/(LEVEL-2) FROM DUAL CONNECT BY LEVEL<5",n);q("SELECT 10/(LEVEL-3) FROM DUAL CONNECT BY LEVEL<6",n);}
    ex("CREATE TABLE NJ (K NUMBER, V NUMBER)");ex("INSERT INTO NJ SELECT LEVEL, CASE LEVEL WHEN 2 THEN NULL WHEN 3 THEN NULL ELSE LEVEL END FROM DUAL CONNECT BY LEVEL<7");
    q("SELECT COUNT(V) FROM NJ",1);q("SELECT COUNT(V) FROM NJ",10);q("SELECT MOD(K,3)||' '||COUNT(V) FROM NJ GROUP BY MOD(K,3) ORDER BY 1",1);q("SELECT K, SUM(V) OVER () FROM NJ ORDER BY K",1);q("SELECT COUNT(*) FROM NJ",1);
    ex("INSERT INTO NJ SELECT 100, SUM(V) FROM NJ");ex("UPDATE NJ SET V = (SELECT MAX(V) FROM NJ) WHERE K = 1");ex("DELETE FROM NJ WHERE K > (SELECT MAX(V) FROM NJ)");
    ex("CREATE PROCEDURE PJ AS BEGIN NOSUCH; END;");ex("CREATE FORCE VIEW VJ AS SELECT * FROM NOSUCH");ex("CREATE TRIGGER TJ BEFORE INSERT ON NJ BEGIN NOSUCH; END;");ex("ALTER PROCEDURE PJ COMPILE");ex("CREATE OR REPLACE PROCEDURE PJ AS BEGIN NULL; END;");
    ex("DROP PROCEDURE PJ");ex("DROP VIEW VJ");ex("DROP TABLE NJ PURGE");
  }
}
