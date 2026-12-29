import java.sql.*;
/** As m8.py, with the JDBC driver, by one row (setFetchSize(1)): a cursor FOR UPDATE by executeQuery, and as a REF CURSOR which a block opens. */
public class J8 {
  static Connection c;
  static String after(String q,boolean ref,int before,String ends){
    StringBuilder b=new StringBuilder();
    try(PreparedStatement s=ref?c.prepareCall("DECLARE Q SYS_REFCURSOR; BEGIN OPEN Q FOR '"+q+"'; :1 := Q; END;"):c.prepareStatement(q);Statement e=c.createStatement()){
      s.setFetchSize(1);
      ResultSet r;
      if(ref){((CallableStatement)s).registerOutParameter(1,Types.REF_CURSOR);s.execute();r=((CallableStatement)s).getObject(1,ResultSet.class);r.setFetchSize(1);}
      else r=s.executeQuery();
      for(int i=0;i<before;i++)b.append(fetch(r));
      b.append('<').append(ends).append("> ");
      if(ends.equals("COMMIT"))c.commit();else if(ends.equals("ROLLBACK"))c.rollback();else e.execute(ends);
      for(int i=0;i<3;i++)b.append(fetch(r));
    }catch(SQLException e){return b+"execute "+e.getErrorCode();}
    return b.toString();
  }
  static String fetch(ResultSet r){try{return r.next()?r.getInt(1)+" ":"none ";}catch(SQLException e){return "ORA-"+e.getErrorCode()+" ";}}
  public static void main(String[] a)throws Exception{
    c=DriverManager.getConnection("jdbc:oracle:thin:@//localhost:1521/FREEPDB1","T0911","T0911");c.setAutoCommit(false);
    try(Statement s=c.createStatement()){s.execute("CREATE TABLE N8 (K NUMBER)");s.execute("INSERT INTO N8 SELECT LEVEL FROM DUAL CONNECT BY LEVEL < 7");}
    c.commit();
    String q="SELECT K FROM N8 ORDER BY K FOR UPDATE";
    for(boolean ref:new boolean[]{false,true})for(int before:new int[]{0,1,2,3,6,7})for(String ends:new String[]{"COMMIT","ROLLBACK","BEGIN COMMIT; END;"})
      System.out.println((ref?"REF CURSOR":"executeQuery")+" | "+after(q,ref,before,ends));
    for(boolean ref:new boolean[]{false,true}){
      try(Statement s=c.createStatement()){s.execute("SAVEPOINT A8");}
      System.out.println((ref?"REF CURSOR":"executeQuery")+", savepoint before the OPEN | "+after(q,ref,2,"ROLLBACK TO A8"));c.rollback();
      System.out.println((ref?"REF CURSOR":"executeQuery")+", error in the select list | "+after("SELECT 10/(K-1) FROM N8 WHERE K < 2 FOR UPDATE",ref,2,"COMMIT"));
      System.out.println((ref?"REF CURSOR":"executeQuery")+", error in the WHERE | "+after("SELECT K FROM N8 WHERE 10/(K-3) < 20 FOR UPDATE",ref,2,"COMMIT"));
    }
    try(Statement s=c.createStatement()){s.execute("DROP TABLE N8 PURGE");}
  }
}
