import java.sql.*;
public class J2 {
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
    ex("CREATE TABLE NJ (K NUMBER, V NUMBER)");ex("INSERT INTO NJ SELECT LEVEL, CASE LEVEL WHEN 2 THEN NULL WHEN 3 THEN NULL ELSE LEVEL END FROM DUAL CONNECT BY LEVEL<7");
q("SELECT 1 FROM DUAL UNION ALL SELECT COUNT(V) FROM NJ",1);q("SELECT 1 FROM DUAL UNION ALL SELECT 2 FROM DUAL UNION ALL SELECT COUNT(V) FROM NJ",1);q("SELECT K FROM NJ WHERE K < (SELECT MAX(V) FROM NJ) ORDER BY K",1);
ex("DECLARE N NUMBER; BEGIN SELECT COUNT(V) INTO N FROM NJ; END;");ex("BEGIN EXECUTE IMMEDIATE 'CREATE PROCEDURE PJ AS BEGIN NOSUCH; END;'; END;");ex("UPDATE NJ SET K = K");ex("DELETE FROM NJ WHERE K = 1");
q("SELECT 10/(K-4) FROM NJ ORDER BY K",1);q("SELECT 10/(K-2) FROM NJ ORDER BY 1",1);q("SELECT SUM(10/(K-4)) FROM NJ",1);q("SELECT 10/(K-2) FROM NJ FOR UPDATE",1);q("SELECT K FROM NJ WHERE K > TO_NUMBER('x')",1);q("SELECT NOSUCH FROM NJ",1);
for(String t:new String[]{"SELECT COUNT(V) FROM NJ","SELECT 10/(K-2) FROM NJ ORDER BY K","SELECT 10/(K-3) FROM NJ ORDER BY K","SELECT 10/(K-4) FROM NJ ORDER BY 1","SELECT SUM(10/(K-4)) FROM NJ","SELECT 10/(K-2) FROM NJ FOR UPDATE","SELECT K FROM NJ WHERE K > TO_NUMBER('x')","SELECT NOSUCH FROM NJ"}){
 System.out.println("REF "+t);try(CallableStatement s=c.prepareCall("BEGIN OPEN ? FOR "+t+"; END;")){s.registerOutParameter(1,Types.REF_CURSOR);s.execute();System.out.println("  open ok stmt"+w(s.getWarnings()));ResultSet r=s.getObject(1,ResultSet.class);r.setFetchSize(1);
 for(int i=1;i<7;i++){try{boolean b=r.next();System.out.println("  next "+i+" "+b+(b?" "+r.getString(1):"")+" stmt"+w(s.getWarnings())+" rs"+w(r.getWarnings())+" rstmt"+w(r.getStatement()==null?null:r.getStatement().getWarnings()));if(!b)break;}catch(SQLException e){System.out.println("  next "+i+" "+e.getErrorCode()+" "+e.getMessage().split("\n")[0]);}}
 }catch(SQLException e){System.out.println("  open "+e.getErrorCode()+" "+e.getMessage().split("\n")[0]);}}
ex("DROP PROCEDURE PJ");ex("DROP TABLE NJ PURGE");
  }
}
